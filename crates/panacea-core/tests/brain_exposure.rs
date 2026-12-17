#![cfg(feature = "compartment-pk")]

use aequitas::systems::si::quantities::{
    AmountOfSubstance, Dimensionless, FirstOrderRateConstant, MolarConcentration, Time, Volume,
    VolumetricFlowRate,
};
use eunomia::RealField;
use horae::{
    integration::{
        StepWorkspace, step_into,
        tableau::{Euler, Rk4},
    },
    system::ExplicitSystem,
    time::{Instant, StepSize},
};
use panacea_core::pk::{
    brain_exposure::{
        BrainBarrier, BrainExposure, BrainExposureError, CompetitiveEfflux, MolarAmountRate,
        STATE_LEN,
    },
    oral_exposure::{OralExposure, OralRates},
};
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

fn fixture<T: RealField>(
    plasma: (T, T),
    brain: (T, T),
    permeability: T,
    efflux: Option<CompetitiveEfflux<T>>,
) -> BrainExposure<T> {
    let oral = OralExposure::new(
        OralRates {
            absorption: FirstOrderRateConstant::from_base(T::ZERO),
            elimination: FirstOrderRateConstant::from_base(T::ZERO),
        },
        Volume::from_base(plasma.0),
        Dimensionless::from_base(plasma.1),
    )
    .unwrap();
    BrainExposure::new(
        oral,
        Volume::from_base(brain.0),
        Dimensionless::from_base(brain.1),
        BrainBarrier::new(VolumetricFlowRate::from_base(permeability), efflux).unwrap(),
    )
    .unwrap()
}

fn efflux<T: RealField>(capacity: T, competitor: T, affinity: T) -> CompetitiveEfflux<T> {
    CompetitiveEfflux::new(
        MolarAmountRate::from_base(capacity),
        MolarConcentration::from_base(T::ONE),
        MolarConcentration::from_base(competitor),
        MolarConcentration::from_base(affinity),
    )
    .unwrap()
}

fn start<T: RealField>() -> Instant<T> {
    Instant::new(Time::from_base(T::ZERO)).unwrap()
}

fn competition<T: RealField>() {
    let (zero, one, two) = (T::ZERO, T::ONE, T::from_integer(2));
    let three = T::from_integer(3);
    let input = info_span!("arrange").in_scope(|| [zero, T::from_integer(5), zero, zero, one, two]);
    for (competitor, expected) in [(zero, -three), (two, zero), (two * three, three / two)] {
        let model = fixture(
            (two, one),
            (one, one),
            two,
            Some(efflux(T::from_integer(12), competitor, one)),
        );
        let (derivative, observation) = info_span!("act").in_scope(|| {
            let mut derivative = [T::NAN; STATE_LEN];
            model.evaluate(start(), &input, &mut derivative).unwrap();
            (derivative, model.observe(&input).unwrap())
        });
        info_span!("assert").in_scope(|| {
            assert_eq!(
                derivative,
                [zero, -expected, zero, input[1] / two, expected, one]
            );
            assert_eq!(observation.brain_amount.into_base(), one);
            assert_eq!(observation.unbound_brain.into_base(), one);
            assert_eq!(
                observation.unbound_exposure,
                observation.unbound_brain * Time::from_base(two)
            );
            assert_eq!(observation.oral.unbound_plasma.into_base(), input[1] / two);
            assert_eq!(
                model
                    .initial_state(AmountOfSubstance::from_base(three))
                    .unwrap(),
                [three, zero, zero, zero, zero, zero]
            );
            let mut boundary = input;
            boundary[4] = zero;
            let mut rates = [T::NAN; STATE_LEN];
            model.evaluate(start(), &boundary, &mut rates).unwrap();
            assert_eq!(rates[4], input[1]);
            boundary[4] = one;
            boundary[1] = zero;
            model.evaluate(start(), &boundary, &mut rates).unwrap();
            assert!(rates[1] >= two);
            assert_eq!(rates[1], -rates[4]);
        });
    }
}

#[test]
fn competition_changes_flux_direction_and_preserves_amount() {
    trace::traced(|| {
        competition::<f32>();
        competition::<f64>();
    });
}

fn passive_trajectory<T: RealField>() {
    const STEPS: i64 = 16;
    let (model, step, mut initial, mut workspace) = info_span!("arrange").in_scope(|| {
        let two = T::from_integer(2);
        (
            fixture((two, T::ONE), (T::ONE, T::ONE / two), two, None),
            StepSize::new(Time::from_base(T::ONE / T::from_integer(STEPS))).unwrap(),
            [T::ZERO, T::ONE, T::ZERO, T::ZERO, T::ZERO, T::ZERO],
            StepWorkspace::<T, 4>::new(STATE_LEN).unwrap(),
        )
    });
    let time = info_span!("act").in_scope(|| {
        let mut time = start();
        let mut output = [T::NAN; STATE_LEN];
        for _ in 0..STEPS {
            time = step_into(
                &model,
                Rk4,
                time,
                step,
                &initial,
                &mut output,
                &mut workspace,
            )
            .unwrap()
            .end();
            core::mem::swap(&mut initial, &mut output);
        }
        time
    });
    info_span!("assert").in_scope(|| {
        // Exact rational R(-1/8)^16 and independently evaluated exp(-2).
        let discrete = [
            0.567_667_947_234_684_5,
            0.358_083_013_191_328_85,
            0.432_332_052_765_315_44,
            0.141_916_986_808_671_13,
        ];
        let continuous = [
            0.567_667_641_618_306_3,
            0.358_083_089_595_423_4,
            0.432_332_358_381_693_65,
            0.141_916_910_404_576_57,
        ];
        let bound = T::from_integer(128 * STEPS + 2) * T::EPSILON;
        assert_eq!(*time.as_time().as_base(), T::ONE);
        assert_eq!(initial[0], T::ZERO);
        assert_eq!(initial[2], T::ZERO);
        for ((value, exact), analytical) in [initial[1], initial[3], initial[4], initial[5]]
            .into_iter()
            .zip(discrete)
            .zip(continuous)
        {
            assert!(
                (value - T::from_f64(exact)).abs() <= bound,
                "{value:?} != {exact}"
            );
            assert!((value - T::from_f64(analytical)).abs() <= bound + T::from_f64(3.1e-7));
        }
        assert!((initial[1] + initial[4] - T::ONE).abs() <= bound);
        let report = model.observe(&initial).unwrap();
        assert_eq!(
            report.unbound_brain.into_base(),
            initial[4] / T::from_integer(2)
        );
    });
}

#[test]
fn passive_trajectory_and_auc_match_independent_references() {
    trace::traced(|| {
        passive_trajectory::<f32>();
        passive_trajectory::<f64>();
    });
}

fn range<T: RealField>(minimum: i32, midpoint: i32) {
    let (zero, one, two) = (T::ZERO, T::ONE, T::from_integer(2));
    let (tiny, large, passive, model) = info_span!("arrange").in_scope(|| {
        let large = one.scale_binary(midpoint);
        (
            one.scale_binary(minimum),
            large,
            fixture((one, one / two), (one, one), two, None),
            fixture(
                (one, one),
                (one, one),
                zero,
                Some(efflux(large, large, one / large)),
            ),
        )
    });
    let mut output = [T::NAN; STATE_LEN];
    let (passive_rates, efflux_rates) = info_span!("act").in_scope(|| {
        passive
            .evaluate(start(), &[zero, tiny, zero, zero, zero, zero], &mut output)
            .unwrap();
        let passive_rates = output;
        model
            .evaluate(start(), &[zero, zero, zero, zero, large, zero], &mut output)
            .unwrap();
        (passive_rates, output)
    });
    info_span!("assert").in_scope(|| {
        assert_eq!(passive_rates, [zero, -tiny, zero, zero, tiny, zero]);
        assert_eq!(efflux_rates, [zero, one, zero, zero, -one, large]);

        let invalid = [zero, zero, zero, zero, one, -one];
        assert_eq!(
            model.evaluate(start(), &invalid, &mut output),
            Err(BrainExposureError::State { index: 5 })
        );
        assert_eq!(
            model.evaluate(start(), &invalid[..5], &mut output),
            Err(BrainExposureError::Shape)
        );
        assert_eq!(output, efflux_rates);
        let overflow = fixture((one, one), (one, one), T::max_value(), None);
        assert_eq!(
            overflow.evaluate(start(), &[zero, two, zero, zero, zero, zero], &mut output),
            Err(BrainExposureError::BarrierFlux)
        );
        assert_eq!(output, efflux_rates);
        assert!(matches!(
            CompetitiveEfflux::new(
                MolarAmountRate::from_base(one),
                MolarConcentration::from_base(one),
                MolarConcentration::from_base(one),
                MolarConcentration::from_base(zero)
            ),
            Err(BrainExposureError::CompetitorAffinity)
        ));
    });
}

#[test]
fn native_range_boundaries_and_errors_preserve_output() {
    trace::traced(|| {
        range::<f32>(-149, 64);
        range::<f64>(-1074, 512);
    });
}

fn oral_ledger<T: RealField>() {
    let (eight, two, one, zero) = (T::from_integer(8), T::from_integer(2), T::ONE, T::ZERO);
    let (model, state, step, mut workspace) = info_span!("arrange").in_scope(|| {
        let oral = OralExposure::new(
            OralRates {
                absorption: FirstOrderRateConstant::from_base(one),
                elimination: FirstOrderRateConstant::from_base(one / two),
            },
            Volume::from_base(two),
            Dimensionless::from_base(one),
        )
        .unwrap();
        let barrier = BrainBarrier::new(
            VolumetricFlowRate::from_base(two),
            Some(efflux(T::from_integer(12), zero, one)),
        )
        .unwrap();
        let model = BrainExposure::new(
            oral,
            Volume::from_base(one),
            Dimensionless::from_base(one),
            barrier,
        )
        .unwrap();
        (
            model,
            [
                T::from_integer(4),
                T::from_integer(5),
                zero,
                zero,
                one,
                zero,
            ],
            StepSize::new(Time::from_base(one / eight)).unwrap(),
            StepWorkspace::<T, 1>::new(STATE_LEN).unwrap(),
        )
    });
    let mut output = [T::NAN; STATE_LEN];
    let report = info_span!("act").in_scope(|| {
        step_into(
            &model,
            Euler,
            start(),
            step,
            &state,
            &mut output,
            &mut workspace,
        )
        .unwrap()
    });
    info_span!("assert").in_scope(|| {
        assert_eq!(*report.end().as_time().as_base(), one / eight);
        // At the initial state, absorption is 4, elimination is 5/2 and net
        // transfer is -3 mol/s. Plasma credits both absorption and return.
        assert_eq!(
            output,
            [
                T::from_integer(7) / two,
                T::from_integer(89) / (two * eight),
                T::from_integer(5) / (two * eight),
                T::from_integer(5) / (two * eight),
                T::from_integer(5) / eight,
                one / eight
            ]
        );
        assert_eq!(
            output[0] + output[1] + output[2] + output[4],
            T::from_integer(10)
        );
    });
}

#[test]
fn oral_absorption_elimination_and_barrier_share_the_amount_ledger() {
    trace::traced(|| {
        oral_ledger::<f32>();
        oral_ledger::<f64>();
    });
}
