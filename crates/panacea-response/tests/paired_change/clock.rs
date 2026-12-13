//! A shift of the input and all observation instants must cancel.
use super::{fixture, pk, trace, tracer};
use aequitas::systems::si::{quantities::Time, units::Minute};
use eunomia::{RealField, UnitScalar};
use horae::time::Instant;
use panacea_core::pd::SamplingClock;
use panacea_response::{DirectCellKill, ResponseCourse};
use tracing::info_span;

fn check<T: RealField + UnitScalar>() {
    let one = T::ONE;
    let assay = fixture::assay();
    let (fit, model, points) = info_span!("arrange").in_scope(|| {
        let points = [-2, -1, 1]
            .map(|m| Instant::new(Time::from_unit::<Minute>(T::from_integer(m))).unwrap());
        (
            fixture::fit(&assay, one, one, one),
            pk(
                one,
                T::from_f64(core::f64::consts::LN_2) / T::from_integer(60),
            ),
            points,
        )
    });
    let tracers = [tracer("A", &model)];
    let models = [DirectCellKill::new(&fit).unwrap()];
    let mut offsets = [Time::from_base(-one); 3];
    let address = offsets.as_ptr();
    let clock = info_span!("act")
        .in_scope(|| SamplingClock::new(points[0], &points, &mut offsets).unwrap());
    let course = clock.course(&tracers);
    let response = ResponseCourse::new(&models, &course).unwrap();
    info_span!("assert").in_scope(|| {
        assert_eq!(course.times.as_ptr(), address);
        assert_eq!(response.samples().len(), 3);
        for (sample, (seconds, denominator)) in response.samples().zip([(0, 2), (60, 3), (180, 9)])
        {
            let row = sample.unwrap();
            assert_eq!(row.elapsed, Time::from_base(T::from_integer(seconds)));
            let concentration = row.monotherapies[0].concentration.unwrap().into_base();
            // One unit at input, one half-life per minute. Hill odds equal
            // concentration, so the independent result is 1/(1 + 2^minutes).
            let expected = one / T::from_integer(denominator);
            let effect = row.fraction_killed.into_base();
            let expected_c = one / T::from_integer(denominator - 1);
            assert!(
                (concentration - expected_c).abs() <= T::from_integer(8) * T::EPSILON * expected_c
            );
            // The integer-count replay in docs/response-course.md covers
            // larger log odds and twice this slope.
            assert!((effect - expected).abs() <= T::from_integer(64) * T::EPSILON * expected);
        }
    });
}

#[test]
fn shifted_input_reaches_assay_in_elapsed_seconds() {
    trace::traced(|| {
        check::<f32>();
        check::<f64>();
    });
}
