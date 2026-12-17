use aequitas::systems::si::quantities::{AmountOfSubstance, FirstOrderRateConstant, Time, Volume};
use eunomia::RealField;
use panacea_core::pk::{OneCompartment, PkError};
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

fn compare<T: RealField>(
    words: [u64; 7],
    mode: &str,
    decode: impl Fn(u64) -> T,
    encode: impl Fn(T) -> u64,
) {
    let [
        amount,
        rate,
        elapsed,
        volume,
        remaining,
        eliminated,
        concentration,
    ] = words;
    let model = info_span!("arrange").in_scope(|| {
        OneCompartment::new(
            AmountOfSubstance::from_base(decode(amount)),
            Volume::from_base(decode(volume)),
            FirstOrderRateConstant::from_base(decode(rate)),
        )
        .unwrap()
    });
    let result = info_span!("act").in_scope(|| model.at(Time::from_base(decode(elapsed))));
    info_span!("assert").in_scope(|| {
        if decode(concentration) == T::INFINITY {
            assert!(matches!(result, Err(PkError::ConcentrationOutOfRange)));
            return;
        }
        let state = result.unwrap();
        let values = [
            (state.remaining.into_base(), remaining),
            (state.eliminated.into_base(), eliminated),
            (state.concentration.into_base(), concentration),
        ];
        if mode == "exact" {
            for (actual, reference) in values {
                assert_eq!(encode(actual), reference, "{words:x?}");
            }
        } else if mode == "scaled" {
            // Compare on the output lattice so the tolerance also works
            // when the correct result is subnormal.
            for (actual, reference) in values {
                assert!(actual.is_finite() && actual >= T::ZERO);
                assert_eq!(actual == T::ZERO, reference == 0, "{words:x?}");
                let ulps = encode(actual).abs_diff(reference);
                assert!(
                    ulps <= 4,
                    "{words:x?}: {actual:?} versus {:?} ({ulps} ulps)",
                    decode(reference)
                );
            }
            let accounted = state.remaining.into_base() + state.eliminated.into_base();
            assert!(encode(accounted).abs_diff(amount) <= 4, "{words:x?}");
        } else {
            let two = T::ONE + T::ONE;
            let four = two + two;
            for (actual, reference) in values {
                let reference = decode(reference);
                assert!(
                    (actual - reference).abs() <= (four * T::EPSILON) * reference,
                    "{words:x?}: {actual:?} versus {reference:?}"
                );
            }
            let accounted = state.remaining.into_base() + state.eliminated.into_base();
            let initial = decode(amount);
            assert!((accounted - initial).abs() <= ((four + T::ONE) * T::EPSILON) * initial);
        }
    });
}

#[test]
fn independent_high_precision_reference_covers_both_scalar_formats() {
    trace::traced(|| {
        let mut checked = [0; 2];
        for row in include_str!("fixtures/pk_reference.txt").lines().skip(1) {
            let mut columns = row.split_ascii_whitespace();
            let format = columns.next().unwrap();
            let mode = columns.next().unwrap();
            let words =
                core::array::from_fn(|_| u64::from_str_radix(columns.next().unwrap(), 16).unwrap());
            assert!(columns.next().is_none());
            match format {
                "binary32" => {
                    compare(
                        words,
                        mode,
                        |word| f32::from_bits(u32::try_from(word).unwrap()),
                        |value| u64::from(value.to_bits()),
                    );
                    checked[0] += 1;
                }
                "binary64" => {
                    compare(words, mode, f64::from_bits, f64::to_bits);
                    checked[1] += 1;
                }
                _ => panic!("unknown fixture format {format}"),
            }
        }
        assert_eq!(checked, [114, 114]);
    });
}

fn signed_zero<T: RealField>() {
    let (model, negative_zero) = info_span!("arrange").in_scope(|| {
        let negative_zero = -T::ZERO;
        let model = OneCompartment::new(
            AmountOfSubstance::from_base(T::ONE),
            Volume::from_base(T::ONE),
            FirstOrderRateConstant::from_base(T::ONE),
        )
        .unwrap();
        (model, negative_zero)
    });
    let state = info_span!("act").in_scope(|| model.at(Time::from_base(negative_zero)).unwrap());
    info_span!("assert").in_scope(|| {
        assert_eq!(state.remaining.into_base(), T::ONE);
        assert_eq!(state.concentration.into_base(), T::ONE);
        assert_eq!(state.eliminated.into_base(), T::ZERO);
        assert!(state.eliminated.into_base().is_sign_negative());
    });
}

#[test]
fn zero_time_preserves_the_signed_zero_result() {
    trace::traced(|| {
        signed_zero::<f32>();
        signed_zero::<f64>();
    });
}
