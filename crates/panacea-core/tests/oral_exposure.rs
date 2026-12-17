#![cfg(feature = "compartment-pk")]

use aequitas::systems::si::quantities::{
    AmountOfSubstance, Dimensionless, FirstOrderRateConstant, Time, Volume,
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
use panacea_core::pk::oral_exposure::{OralExposure, OralExposureError, OralRates, STATE_LEN};
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

fn fixture<T: RealField>(ke: T) -> OralExposure<T> {
    let two = T::from_integer(2);
    OralExposure::new(
        OralRates {
            absorption: FirstOrderRateConstant::from_base(T::ONE),
            elimination: FirstOrderRateConstant::from_base(ke),
        },
        Volume::from_base(two),
        Dimensionless::from_base(T::ONE / two),
    )
    .unwrap()
}

fn start<T: RealField>() -> Instant<T> {
    Instant::new(Time::from_base(T::ZERO)).unwrap()
}

fn dyadic_steps<T: RealField>() {
    let (model, initial, step) = info_span!("arrange").in_scope(|| {
        let model = fixture(T::ONE);
        let initial = model
            .initial_state(AmountOfSubstance::from_base(T::from_integer(8)))
            .unwrap();
        let step = StepSize::new(Time::from_base(T::ONE / T::from_integer(2))).unwrap();
        (model, initial, step)
    });

    let (first, second, derivative, end) = info_span!("act").in_scope(|| {
        let mut first = [T::NAN; STATE_LEN];
        let mut second = [T::NAN; STATE_LEN];
        let mut derivative = [T::NAN; STATE_LEN];
        let mut workspace = StepWorkspace::<T, 1>::new(STATE_LEN).unwrap();
        let report = step_into(
            &model,
            Euler,
            start(),
            step,
            &initial,
            &mut first,
            &mut workspace,
        )
        .unwrap();
        model
            .evaluate(report.end(), &first, &mut derivative)
            .unwrap();
        let report = step_into(
            &model,
            Euler,
            report.end(),
            step,
            &first,
            &mut second,
            &mut workspace,
        )
        .unwrap();
        (first, second, derivative, report.end())
    });

    info_span!("assert").in_scope(|| {
        assert_eq!(
            core::mem::size_of::<OralExposure<T>>(),
            4 * core::mem::size_of::<T>()
        );
        let zero = T::ZERO;
        let two = T::from_integer(2);
        let four = T::from_integer(4);
        let half = T::ONE / two;
        assert_eq!(first, [four, four, zero, zero]);
        assert_eq!(derivative, [-four, zero, four, T::ONE]);
        assert_eq!(second, [two, four, two, half]);
        assert_eq!(*end.as_time().as_base(), T::ONE);
        let report = model.observe(&second).unwrap();
        assert_eq!(report.depot_amount.into_base(), two);
        assert_eq!(report.plasma_amount.into_base(), four);
        assert_eq!(report.eliminated_amount.into_base(), two);
        assert_eq!(report.unbound_plasma.into_base(), T::ONE);
        assert_eq!(
            report.unbound_exposure,
            report.unbound_plasma * Time::from_base(half)
        );
    });
}

#[test]
fn amount_balance_and_exposure_match_exact_steps() {
    trace::traced(|| {
        dyadic_steps::<f32>();
        dyadic_steps::<f64>();
    });
}

fn reference_trajectories<T: RealField>() {
    // Exact rational RK4 polynomial and independent 80-digit analytic solution.
    let cases = info_span!("arrange").in_scope(|| {
        [
            (
                [
                    0.367_879_490_452_570_85,
                    0.632_120_509_547_429_2,
                    0.0,
                    0.091_969_872_613_142_71,
                ],
                [
                    0.367_879_441_171_442_33,
                    0.632_120_558_828_557_7,
                    0.0,
                    0.091_969_860_292_860_58,
                ],
            ),
            (
                [
                    0.367_879_490_452_570_85,
                    0.367_879_241_476_387_4,
                    0.264_241_268_071_041_76,
                    0.066_060_317_017_760_44,
                ],
                [
                    0.367_879_441_171_442_33,
                    0.367_879_441_171_442_33,
                    0.264_241_117_657_115_33,
                    0.066_060_279_414_278_83,
                ],
            ),
            (
                [
                    0.367_879_490_452_570_85,
                    0.232_543_595_983_201_76,
                    0.399_576_913_564_227_37,
                    0.049_947_114_195_528_42,
                ],
                [
                    0.367_879_441_171_442_33,
                    0.232_544_157_934_829_63,
                    0.399_576_400_893_728_03,
                    0.049_947_050_111_716_004,
                ],
            ),
        ]
    });
    const STEPS: i64 = 16;
    let step = StepSize::new(Time::from_base(T::ONE / T::from_integer(STEPS))).unwrap();
    let mut workspace = StepWorkspace::<T, 4>::new(STATE_LEN).unwrap();
    let bound = T::from_integer(128 * STEPS + 2) * T::EPSILON;
    for (ke, (discrete, analytical)) in (0..).zip(cases) {
        let model = fixture(T::from_integer(ke));
        let (time, state) = info_span!("act").in_scope(|| {
            let mut time = start();
            let mut state = model
                .initial_state(AmountOfSubstance::from_base(T::ONE))
                .unwrap();
            let mut next = [T::NAN; STATE_LEN];
            for _ in 0..STEPS {
                let report =
                    step_into(&model, Rk4, time, step, &state, &mut next, &mut workspace).unwrap();
                time = report.end();
                std::mem::swap(&mut state, &mut next);
            }
            (time, state)
        });
        info_span!("assert").in_scope(|| {
            assert_eq!(*time.as_time().as_base(), T::ONE);
            for ((actual, exact), continuous) in state.into_iter().zip(discrete).zip(analytical) {
                assert!(
                    (actual - T::from_f64(exact)).abs() <= bound,
                    "{ke}: {actual:?} != {exact}"
                );
                let continuous_bound = bound + T::from_f64(6e-7);
                assert!((actual - T::from_f64(continuous)).abs() <= continuous_bound);
            }
        });
    }
}

#[test]
fn independent_references_cover_zero_equal_and_unequal_elimination_rates() {
    trace::traced(|| {
        reference_trajectories::<f32>();
        reference_trajectories::<f64>();
    });
}

fn range_and_invalid_state<T: RealField>(minimum_exponent: i32) {
    let (model, input, minimum) = info_span!("arrange").in_scope(|| {
        let minimum = T::ONE.scale_binary(minimum_exponent);
        let model = OralExposure::new(
            OralRates {
                absorption: FirstOrderRateConstant::from_base(T::from_integer(2)),
                elimination: FirstOrderRateConstant::from_base(T::ZERO),
            },
            Volume::from_base(minimum),
            Dimensionless::from_base(minimum),
        )
        .unwrap();
        let input = [T::ZERO, T::ONE / T::from_integer(2), T::ZERO, T::ZERO];
        (model, input, minimum)
    });
    let mut output = [T::ONE; STATE_LEN];
    let report = info_span!("act").in_scope(|| {
        model.evaluate(start(), &input, &mut output).unwrap();
        model.observe(&input).unwrap()
    });
    info_span!("assert").in_scope(|| {
        assert_eq!(report.unbound_plasma.into_base(), input[1]);
        assert_eq!(output, [T::ZERO, T::ZERO, T::ZERO, input[1]]);
        let before = output;
        let mut invalid = input;
        invalid[3] = -minimum;
        assert_eq!(
            model.evaluate(start(), &invalid, &mut output),
            Err(OralExposureError::State { index: 3 })
        );
        invalid = input;
        invalid[0] = T::max_value();
        assert_eq!(
            model.evaluate(start(), &invalid, &mut output),
            Err(OralExposureError::AbsorptionFlux)
        );
        assert_eq!(
            model.evaluate(start(), &input[..2], &mut output),
            Err(OralExposureError::Shape)
        );
        assert_eq!(output, before);
        assert_eq!(
            model.initial_state(AmountOfSubstance::from_base(-minimum)),
            Err(OralExposureError::InitialAmount)
        );
        assert!(matches!(
            OralExposure::new(
                OralRates {
                    absorption: FirstOrderRateConstant::from_base(T::ONE),
                    elimination: FirstOrderRateConstant::from_base(T::ZERO),
                },
                Volume::from_base(T::ONE),
                Dimensionless::from_base(T::ONE + T::EPSILON),
            ),
            Err(OralExposureError::UnboundFraction)
        ));
        let tiny_volume = OralExposure::new(
            OralRates {
                absorption: FirstOrderRateConstant::from_base(T::ZERO),
                elimination: FirstOrderRateConstant::from_base(T::from_integer(2)),
            },
            Volume::from_base(minimum),
            Dimensionless::from_base(T::ONE),
        )
        .unwrap();
        let overflow = [T::ZERO, T::max_value(), T::ZERO, T::ZERO];
        assert_eq!(
            tiny_volume.evaluate(start(), &overflow, &mut output),
            Err(OralExposureError::EliminationFlux)
        );
        let out_of_range = [T::ZERO, T::ONE, T::ZERO, T::ZERO];
        assert_eq!(
            tiny_volume.evaluate(start(), &out_of_range, &mut output),
            Err(OralExposureError::FreeConcentrationOutOfRange)
        );
        assert!(matches!(
            tiny_volume.observe(&out_of_range),
            Err(OralExposureError::FreeConcentrationOutOfRange)
        ));
        assert_eq!(output, before);
    });
}

#[test]
fn exposure_recovers_underflow_and_invalid_steps_preserve_output() {
    trace::traced(|| {
        range_and_invalid_state::<f32>(-149);
        range_and_invalid_state::<f64>(-1074);
    });
}

#[test]
fn zero_absorption_and_zero_unbound_fraction_have_zero_rates() {
    trace::traced(|| {
        let (model, initial) = info_span!("arrange").in_scope(|| {
            let model = OralExposure::new(
                OralRates {
                    absorption: FirstOrderRateConstant::from_base(0.0_f64),
                    elimination: FirstOrderRateConstant::from_base(0.0),
                },
                Volume::from_base(2.0),
                Dimensionless::from_base(0.0),
            )
            .unwrap();
            let initial = [4.0, 8.0, 1.0, 2.0];
            (model, initial)
        });
        let (derivative, sample) = info_span!("act").in_scope(|| {
            let mut derivative = [f64::NAN; STATE_LEN];
            model.evaluate(start(), &initial, &mut derivative).unwrap();
            (derivative, model.observe(&initial).unwrap())
        });
        info_span!("assert").in_scope(|| {
            assert_eq!(derivative, [0.0; STATE_LEN]);
            assert_eq!(sample.plasma_amount.into_base(), 8.0);
            assert_eq!(sample.unbound_plasma.into_base(), 0.0);
            assert_eq!(sample.unbound_exposure.into_base(), 2.0);
        });
    });
}

#[test]
fn named_rates_keep_absorption_and_elimination_on_their_fields() {
    trace::traced(|| {
        let ka = FirstOrderRateConstant::from_half_life(Time::from_base(1.0));
        let ke = FirstOrderRateConstant::from_base(0.5);
        assert_eq!(ka.into_base(), core::f64::consts::LN_2);
        let volume = Volume::from_base(1.0);
        let fraction = Dimensionless::from_base(1.0);
        let (named, swapped, state) = info_span!("arrange").in_scope(|| {
            let named = OralExposure::new(
                OralRates {
                    absorption: ka,
                    elimination: ke,
                },
                volume,
                fraction,
            )
            .unwrap();
            let swapped = OralExposure::new(
                OralRates {
                    absorption: ke,
                    elimination: ka,
                },
                volume,
                fraction,
            )
            .unwrap();
            (named, swapped, [4.0, 4.0, 0.0, 0.0])
        });
        let (forward, flipped) = info_span!("act").in_scope(|| {
            let mut forward = [f64::NAN; STATE_LEN];
            let mut flipped = [f64::NAN; STATE_LEN];
            named.evaluate(start(), &state, &mut forward).unwrap();
            swapped.evaluate(start(), &state, &mut flipped).unwrap();
            (forward, flipped)
        });
        info_span!("assert").in_scope(|| {
            let absorbed = 4.0 * core::f64::consts::LN_2;
            assert_eq!(forward[0], -absorbed);
            assert_eq!(forward[2], 2.0);
            assert_eq!(flipped[0], -2.0);
            assert_eq!(flipped[2], absorbed);
            assert_ne!(forward[2], flipped[2]);
            assert_eq!(ke.half_life().into_base(), core::f64::consts::LN_2 / 0.5);
        });
    });
}
