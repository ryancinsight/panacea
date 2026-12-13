#![cfg(feature = "pharmacodynamics")]

use aequitas::systems::si::quantities::Time;
use eunomia::RealField;
use horae::time::Instant;
use panacea_core::pd::{ClockError, SamplingClock};
use tracing::info_span;
#[path = "common/trace.rs"]
mod trace;

fn instant<T: RealField>(t: T) -> Instant<T> {
    Instant::new(Time::from_base(t)).unwrap()
}

fn reject<T: RealField, const N: usize>(origin: T, times: [T; N], expected: ClockError) {
    let (points, mut buffer) =
        info_span!("arrange").in_scope(|| (times.map(instant), [Time::from_base(-T::ONE); N]));
    let before = buffer;
    let error = info_span!("act")
        .in_scope(|| SamplingClock::new(instant(origin), &points, &mut buffer).unwrap_err());
    info_span!("assert").in_scope(|| {
        assert_eq!(error, expected);
        assert_eq!(buffer, before);
    });
}

fn boundaries<T: RealField>(least: T) {
    let zero = T::ZERO;
    let one = T::ONE;
    reject(zero, [], ClockError::Empty);
    reject(zero, [-least], ClockError::BeforeOrigin { index: 0 });
    reject(
        -one,
        [-one, zero, -zero],
        ClockError::Unordered { index: 2 },
    );
    reject(-one, [-one, one, zero], ClockError::Unordered { index: 2 });
    reject(
        -T::max_value(),
        [-T::max_value(), zero, T::max_value()],
        ClockError::Overflow { index: 2 },
    );
    // At the round-to-nearest-even tie 1 + eps/2 resolves to 1.
    reject(
        -one,
        [-one, zero, T::EPSILON.scale_binary(-1)],
        ClockError::Collapsed { index: 2 },
    );
    let input = [instant(-one), instant(zero), instant(T::EPSILON)];
    let mut output = [Time::from_base(-one); 3];
    let clock = SamplingClock::new(instant(-one), &input, &mut output).unwrap();
    assert_eq!(clock.origin(), instant(-one));
    assert_eq!(
        clock.offsets(),
        [zero, one, one + T::EPSILON].map(Time::from_base)
    );
    let mut short = [Time::from_base(-one); 2];
    let before = short;
    assert_eq!(
        SamplingClock::new(instant(-one), &input, &mut short).unwrap_err(),
        ClockError::Length {
            points: 3,
            offsets: 2
        }
    );
    assert_eq!(short, before);
    let subnormal = [instant(zero), instant(least)];
    assert_eq!(
        SamplingClock::new(instant(zero), &subnormal, &mut short)
            .unwrap()
            .offsets(),
        [zero, least].map(Time::from_base)
    );
}

#[test]
fn validate_before_writing_offsets() {
    trace::traced(|| {
        boundaries(f32::from_bits(1));
        boundaries(f64::from_bits(1));
    });
}
