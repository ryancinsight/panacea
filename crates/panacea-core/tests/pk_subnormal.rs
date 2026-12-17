use aequitas::systems::si::quantities::{AmountOfSubstance, FirstOrderRateConstant, Time, Volume};
use eunomia::{F32, F64, RealField};
use panacea_core::pk::OneCompartment;
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

fn preserves_elimination<T: RealField>(quantum: T, quarter: T, amount_exponent: i32) {
    let (model, expected) = info_span!("arrange").in_scope(|| {
        let initial = T::ONE.scale_binary(amount_exponent);
        let rate = T::from_integer(3) * quantum;
        let model = OneCompartment::new(
            AmountOfSubstance::from_base(initial),
            Volume::from_base(T::ONE),
            FirstOrderRateConstant::from_base(rate),
        )
        .unwrap();
        // Exact powers of two scale the three subnormal quanta without loss.
        (model, (initial * rate) * quarter)
    });
    let state = info_span!("act").in_scope(|| model.at(Time::from_base(quarter)).unwrap());
    info_span!("assert").in_scope(|| assert_eq!(state.eliminated.into_base(), expected));
}

#[test]
fn preserves_elimination_when_rate_time_rounds_up() {
    trace::traced(|| {
        preserves_elimination(f32::from_bits(1), 0.25, 70);
        preserves_elimination(f64::from_bits(1), 0.25, 670);
        preserves_elimination(F32(f32::from_bits(1)), F32(0.25), 70);
        preserves_elimination(F64(f64::from_bits(1)), F64(0.25), 670);
    });
}

fn midpoint_cases<T: RealField>(quantum: T, half: T) {
    let (one, two) = (T::ONE, T::ONE + T::ONE);
    let three = one + two;
    let (elimination, concentration) = info_span!("arrange").in_scope(|| {
        let elimination = OneCompartment::new(
            AmountOfSubstance::from_base(one),
            Volume::from_base(one),
            FirstOrderRateConstant::from_base(three * quantum),
        )
        .unwrap();
        let concentration = OneCompartment::new(
            AmountOfSubstance::from_base(three * quantum),
            Volume::from_base(two),
            FirstOrderRateConstant::from_base(quantum),
        )
        .unwrap();
        (elimination, concentration)
    });

    let (elimination, concentration, zero_time) = info_span!("act").in_scope(|| {
        (
            elimination.at(Time::from_base(half)).unwrap(),
            concentration.at(Time::from_base(one)).unwrap(),
            concentration.at(Time::from_base(T::ZERO)).unwrap(),
        )
    });

    // At x = 3δ/2 the strict Taylor decrement puts elimination below
    // the midpoint. A concentration of 3δ/2 is also strictly reduced at
    // positive time. With zero time the exact concentration ties to 2δ.
    info_span!("assert").in_scope(|| {
        assert_eq!(elimination.remaining.into_base(), one);
        assert_eq!(elimination.eliminated.into_base(), quantum);
        assert_eq!(concentration.remaining.into_base(), three * quantum);
        assert_eq!(concentration.eliminated.into_base(), T::ZERO);
        assert_eq!(concentration.concentration.into_base(), quantum);
        assert_eq!(zero_time.concentration.into_base(), two * quantum);
    });
}

#[test]
fn positive_decay_rounds_down_at_subnormal_midpoints() {
    trace::traced(|| {
        midpoint_cases(f32::from_bits(1), 0.5);
        midpoint_cases(f64::from_bits(1), 0.5);
        midpoint_cases(F32(f32::from_bits(1)), F32(0.5));
        midpoint_cases(F64(f64::from_bits(1)), F64(0.5));
    });
}

fn integer_half_quanta<T: RealField>(quantum: T, half: T) {
    for rate_quanta in 1_u32..=129 {
        let (model, expected) = info_span!("arrange").in_scope(|| {
            let rate = T::from_integer(i64::from(rate_quanta)) * quantum;
            let model = OneCompartment::new(
                AmountOfSubstance::from_base(T::ONE),
                Volume::from_base(T::ONE),
                FirstOrderRateConstant::from_base(rate),
            )
            .unwrap();
            // Even n gives an exact lattice point before the exponentially
            // small decrement. Odd n gives a midpoint approached from below.
            let expected = T::from_integer(i64::from(rate_quanta / 2)) * quantum;
            (model, expected)
        });
        let state = info_span!("act").in_scope(|| model.at(Time::from_base(half)).unwrap());
        info_span!("assert").in_scope(|| {
            assert_eq!(state.eliminated.into_base(), expected, "n={rate_quanta}");
            assert_eq!(state.remaining.into_base(), T::ONE);
        });
    }
}

#[test]
fn subnormal_floor_rounding_covers_even_and_odd_midpoints() {
    trace::traced(|| {
        integer_half_quanta(f32::from_bits(1), 0.5);
        integer_half_quanta(f64::from_bits(1), 0.5);
    });
}
