#![cfg(feature = "compartment-pk")]

use aequitas::systems::si::quantities::{
    AmountOfSubstance, Dimensionless, FirstOrderRateConstant, Time, Volume, VolumetricFlowRate,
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
    brain_exposure::{BrainBarrier, BrainExposure},
    metabolite_accounting::{MetaboliteAccounting, MetaboliteError, STATE_LEN},
    oral_exposure::{OralExposure, OralRates},
};
use proptest::{prelude::*, test_runner::TestCaseResult};
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

fn parent<T: RealField>(absorption: T, removal: T, permeability: T) -> BrainExposure<T> {
    let oral = OralExposure::new(
        OralRates {
            absorption: FirstOrderRateConstant::from_base(absorption),
            elimination: FirstOrderRateConstant::from_base(removal),
        },
        Volume::from_base(T::from_integer(2)),
        Dimensionless::from_base(T::ONE),
    )
    .unwrap();
    BrainExposure::new(
        oral,
        Volume::from_base(T::ONE),
        Dimensionless::from_base(T::ONE),
        BrainBarrier::new(VolumetricFlowRate::from_base(permeability), None).unwrap(),
    )
    .unwrap()
}

fn model<T: RealField>(
    parent: BrainExposure<T>,
    yield_fraction: T,
    elimination: T,
    volume: T,
    fraction: T,
) -> Result<MetaboliteAccounting<T>, MetaboliteError> {
    MetaboliteAccounting::new(
        parent,
        Dimensionless::from_base(yield_fraction),
        FirstOrderRateConstant::from_base(elimination),
        Volume::from_base(volume),
        Dimensionless::from_base(fraction),
    )
}

fn instant<T: RealField>() -> Instant<T> {
    Instant::new(Time::from_base(T::ZERO)).unwrap()
}

fn ledger<T: RealField>() {
    let (one, zero, two, four, eight) = (
        T::ONE,
        T::ZERO,
        T::from_integer(2),
        T::from_integer(4),
        T::from_integer(8),
    );
    let half = one / two;
    let (system, state, h) = info_span!("arrange").in_scope(|| {
        (
            model(parent(one, half, one), half, half, one, half).unwrap(),
            [
                four,
                T::from_integer(6),
                zero,
                zero,
                two,
                zero,
                two,
                zero,
                zero,
            ],
            Time::from_base(one / four),
        )
    });
    let (next, end, observation) = info_span!("act").in_scope(|| {
        let mut next = [T::NAN; STATE_LEN];
        let mut workspace = StepWorkspace::<T, 1>::new(STATE_LEN).unwrap();
        let report = step_into(
            &system,
            Euler,
            instant(),
            StepSize::new(h).unwrap(),
            &state,
            &mut next,
            &mut workspace,
        )
        .unwrap();
        (next, report.end(), system.observe(&next).unwrap())
    });
    info_span!("assert").in_scope(|| {
        let three = T::from_integer(3);
        assert_eq!(
            next,
            [
                three,
                state[1],
                three / four,
                three / four,
                T::from_integer(9) / four,
                half,
                T::from_integer(17) / eight,
                one / four,
                one / four,
            ]
        );
        assert_eq!(*end.as_time(), h);
        assert_eq!(
            observation.parent.oral.eliminated_amount.into_base(),
            three / four
        );
        assert_eq!(observation.unconverted_parent.into_base(), three / eight);
        assert_eq!(observation.metabolite_amount.into_base(), next[6]);
        assert_eq!(observation.eliminated_metabolite.into_base(), one / four);
        assert_eq!(observation.unbound_metabolite.into_base(), next[6] / two);
        assert_eq!(observation.unbound_exposure.into_base(), one / four);
        assert_eq!(
            next[0]
                + next[1]
                + next[4]
                + observation.unconverted_parent.into_base()
                + next[6]
                + next[7],
            T::from_integer(14)
        );
        assert_eq!(
            system
                .initial_state(AmountOfSubstance::from_base(one))
                .unwrap(),
            [one, zero, zero, zero, zero, zero, zero, zero, zero]
        );
    });
}

#[test]
fn oral_barrier_and_metabolite_share_the_tracer_ledger() {
    trace::traced(|| {
        ledger::<f32>();
        ledger::<f64>();
    });
}

fn equal_rate_reference<T: RealField>() {
    const STEPS: i64 = 16;
    let (system, mut state, mut workspace, step) = info_span!("arrange").in_scope(|| {
        let two = T::from_integer(2);
        let half = T::ONE / two;
        let mut state = [T::ZERO; STATE_LEN];
        state[1] = T::ONE;
        (
            model(parent(T::ZERO, T::ONE, T::ZERO), half, T::ONE, two, half).unwrap(),
            state,
            StepWorkspace::<T, 4>::new(STATE_LEN).unwrap(),
            StepSize::new(Time::from_base(T::ONE / T::from_integer(STEPS))).unwrap(),
        )
    });
    let end = info_span!("act").in_scope(|| {
        let mut output = [T::NAN; STATE_LEN];
        let mut end = instant();
        for _ in 0..STEPS {
            end = step_into(&system, Rk4, end, step, &state, &mut output, &mut workspace)
                .unwrap()
                .end();
            core::mem::swap(&mut state, &mut output);
        }
        end
    });
    info_span!("assert").in_scope(|| {
        let discrete = [
            0.367_879_490_452_570_85,
            0.632_120_509_547_429_2,
            0.316_060_254_773_714_6,
            0.183_939_620_738_193_7,
            0.132_120_634_035_520_88,
            0.033_030_158_508_880_22,
        ];
        let continuous = [
            0.367_879_441_171_442_33,
            0.632_120_558_828_557_7,
            0.316_060_279_414_278_83,
            0.183_939_720_585_721_17,
            0.132_120_558_828_557_67,
            0.033_030_139_707_139_416,
        ];
        let bound = T::from_integer(240 * STEPS + 2) * T::EPSILON;
        assert_eq!(end.as_time().into_base(), T::ONE);
        assert_eq!([state[0], state[4], state[5]], [T::ZERO; 3]);
        for ((actual, rk), exact) in [state[1], state[2], state[3], state[6], state[7], state[8]]
            .into_iter()
            .zip(discrete)
            .zip(continuous)
        {
            assert!(
                (actual - T::from_f64(rk)).abs() <= bound,
                "{actual:?} != {rk}"
            );
            assert!((actual - T::from_f64(exact)).abs() <= bound + T::from_f64(5e-7));
        }
    });
}

#[test]
fn equal_removal_frequencies_match_independent_reference() {
    trace::traced(|| {
        equal_rate_reference::<f32>();
        equal_rate_reference::<f64>();
    });
}

fn range<T: RealField>(minimum_exponent: i32) {
    let (zero, one, two) = (T::ZERO, T::ONE, T::from_integer(2));
    let (parent, state, tiny) = info_span!("arrange").in_scope(|| {
        let tiny = one.scale_binary(minimum_exponent);
        let mut state = [zero; STATE_LEN];
        state[1] = two;
        state[2] = two;
        state[6] = tiny;
        (parent(zero, one, zero), state, tiny)
    });
    let (first, last, sink) = info_span!("act").in_scope(|| {
        let mut output = [T::NAN; STATE_LEN];
        let no_yield = model(parent, zero, zero, one / two, one / two).unwrap();
        no_yield.evaluate(instant(), &state, &mut output).unwrap();
        let first = output;
        let full_yield = model(parent, one, zero, one / two, one / two).unwrap();
        full_yield.evaluate(instant(), &state, &mut output).unwrap();
        (
            first,
            output,
            full_yield
                .observe(&state)
                .unwrap()
                .unconverted_parent
                .into_base(),
        )
    });
    info_span!("assert").in_scope(|| {
        assert_eq!(first, [zero, -two, two, one, zero, zero, zero, zero, tiny]);
        assert_eq!(last, [zero, -two, two, one, zero, zero, two, zero, tiny]);
        assert_eq!(sink, zero);
        for invalid in [-tiny, one + T::EPSILON, T::NAN] {
            assert_eq!(
                model(parent, invalid, zero, one, one).unwrap_err(),
                MetaboliteError::YieldFraction
            );
            assert_eq!(
                model(parent, one, zero, one, invalid).unwrap_err(),
                MetaboliteError::UnboundFraction
            );
        }
        assert_eq!(
            model(parent, one, -tiny, one, one).unwrap_err(),
            MetaboliteError::EliminationRate
        );
        assert_eq!(
            model(parent, one, zero, zero, one).unwrap_err(),
            MetaboliteError::Volume
        );
        let mut output = last;
        let system = model(parent, one, two, one, one).unwrap();
        let mut invalid = state;
        invalid[7] = -tiny;
        assert_eq!(
            system.evaluate(instant(), &invalid, &mut output),
            Err(MetaboliteError::State { index: 7 })
        );
        assert_eq!(
            system.evaluate(instant(), &state[..8], &mut output),
            Err(MetaboliteError::Shape)
        );
        invalid = state;
        invalid[6] = T::max_value();
        assert_eq!(
            system.evaluate(instant(), &invalid, &mut output),
            Err(MetaboliteError::EliminationFlux)
        );
        let concentration_overflow = model(parent, one, zero, one / two, one).unwrap();
        assert_eq!(
            concentration_overflow.evaluate(instant(), &invalid, &mut output),
            Err(MetaboliteError::FreeConcentrationOutOfRange)
        );
        assert_eq!(output, last);
    });
}

#[test]
fn native_range_and_yield_endpoints_preserve_the_output_contract() {
    trace::traced(|| {
        range::<f32>(-149);
        range::<f64>(-1074);
    });
}

fn integer_fluxes<T: RealField>(
    [plasma, metabolite, rate, yield_steps]: [i64; 4],
) -> TestCaseResult {
    let (system, state, scale) = info_span!("arrange").in_scope(|| {
        let scale = T::from_integer(8);
        let yield_fraction = T::from_integer(yield_steps) / scale;
        let elimination = T::from_integer(rate) / scale;
        let system = model(
            parent(T::ZERO, T::ONE, T::ZERO),
            yield_fraction,
            elimination,
            T::ONE,
            T::ONE,
        )
        .unwrap();
        let mut state = [T::ZERO; STATE_LEN];
        state[1] = T::from_integer(plasma);
        state[6] = T::from_integer(metabolite);
        (system, state, scale)
    });
    let output = info_span!("act").in_scope(|| {
        let mut output = [T::NAN; STATE_LEN];
        system.evaluate(instant(), &state, &mut output).unwrap();
        output
    });
    info_span!("assert").in_scope(|| {
        let retained = T::from_integer(plasma * (8 - yield_steps)) / scale;
        let cleared = T::from_integer(rate * metabolite) / scale;
        let available = T::from_integer(plasma * yield_steps - rate * metabolite) / scale;
        prop_assert_eq!(output[1], -T::from_integer(plasma));
        prop_assert_eq!(output[2], T::from_integer(plasma));
        prop_assert_eq!(output[6], available);
        prop_assert_eq!(output[7], cleared);
        prop_assert_eq!(output[8], T::from_integer(metabolite));
        prop_assert_eq!(output[1] + retained + output[6] + output[7], T::ZERO);
        if metabolite == 0 {
            prop_assert!(output[6] >= T::ZERO);
        }
        Ok(())
    })
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        rng_seed: proptest::test_runner::RngSeed::Fixed(60203),
        ..ProptestConfig::default()
    })]
    #[test]
    fn native_derivatives_match_the_integer_flux_ledger(
        plasma in 0_i64..256, metabolite in 0_i64..256, rate in 0_i64..=16, yield_steps in 0_i64..=8,
    ) {
        trace::traced(|| {
            let input = [plasma, metabolite, rate, yield_steps];
            integer_fluxes::<f32>(input)?;
            integer_fluxes::<f64>(input)
        })?;
    }
}
