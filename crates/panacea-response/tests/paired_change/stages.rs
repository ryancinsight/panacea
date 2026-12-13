//! The public path dispatcher must agree with the exhaustive oracle and
//! preserve signed zero, including an original clock borrowed from a peer.
use super::{fixture, pk, scenario, trace, tracer};
use aequitas::systems::si::quantities::Time;
use eunomia::RealField;
use futures_executor::block_on;
use panacea_response::{
    DeclineError, DirectCellKill, ResponseScenarios,
    stages::{Inline, Local, Scheduled, Scoped, StageError, SyncTask},
};
use std::num::NonZeroUsize;
use tracing::info_span;

fn send<F: core::future::Future + Send>(future: F) -> F::Output {
    block_on(future)
}

pub(super) fn compare<T: RealField, const N: usize>(
    set: ResponseScenarios<'_, '_, T, N>,
    first: usize,
    last: usize,
    width: usize,
) {
    let k = NonZeroUsize::new(width).unwrap();
    let budget = NonZeroUsize::new(2).unwrap();
    let expected = set.maximum_decline(first, last);
    let results = info_span!("act", first, last, width).in_scope(|| {
        [
            set.staged(Inline, k).maximum_decline(first, last),
            set.staged(Scoped(SyncTask), k).maximum_decline(first, last),
            block_on(set.staged(Local, k).maximum_decline(first, last, budget)),
            send(
                set.staged(Scheduled, k)
                    .maximum_decline(first, last, budget),
            ),
        ]
    });
    info_span!("assert").in_scope(|| {
        for result in results {
            let got = result.map_err(|error| match error {
                StageError::Item(item) => item,
                StageError::Executor(error) => panic!("worker failure: {error:?}"),
            });
            assert_eq!(got, expected);
            if let (Ok(row), Ok(reference)) = (got, expected) {
                let signs = |x: panacea_response::MaximumDecline<'_, T>| {
                    [
                        x.decline.into_base(),
                        x.lower.into_base(),
                        x.upper.into_base(),
                        x.offsets[0].into_base(),
                        x.offsets[1].into_base(),
                    ]
                    .map(|v| v.is_sign_negative())
                };
                assert_eq!(signs(row), signs(reference));
            }
        }
    });
}

fn edge_cases<T: RealField>() {
    let assay = fixture::assay();
    let one = T::ONE;
    let (fit, flat, slow, fast, times) = info_span!("arrange").in_scope(|| {
        (
            fixture::fit(&assay, one + one, one + one, one.scale_binary(-1)),
            pk(one, T::ZERO),
            pk(one + one, one),
            pk(one, T::from_integer(4096)),
            [T::ZERO, one, one + one, T::from_integer(4096)].map(Time::from_base),
        )
    });
    let mut second = times;
    second[0] = Time::from_base(-T::ZERO);
    let models = [DirectCellKill::new(&fit).unwrap()];
    let a = [tracer("A", &flat)];
    let b = [tracer("A", &slow)];
    let c = [tracer("A", &fast)];
    let rows = [
        scenario("flat", &a, &times),
        scenario("winner", &b, &second),
        scenario("tie", &b, &times),
    ];
    let set = ResponseScenarios::new(&models, &rows).unwrap();
    let result = set.maximum_decline(0, 2).unwrap();
    assert_eq!(result.scenario_id, "winner");
    assert!(result.offsets[0].into_base().is_sign_negative());
    let errors = [rows[0], rows[1], scenario("earlier-time", &c, &times)];
    let failures = ResponseScenarios::new(&models, &errors).unwrap();
    let Err(DeclineError::Sample(error)) = failures.maximum_decline(1, 3) else {
        panic!("expected failure")
    };
    assert_eq!((error.id, error.source.index), ("winner", 3));
    for width in [1, 2, 3, 7, usize::MAX] {
        for (first, last) in [
            (0, 2),
            (1, 2),
            (1, 3),
            (0, 0),
            (2, 1),
            (0, 4),
            (usize::MAX, usize::MAX),
        ] {
            compare(set, first, last, width);
        }
        compare(failures, 1, 3, width);
    }
}

#[test]
fn original_clocks_window_validation_and_path_major_failure() {
    trace::traced(|| {
        edge_cases::<f32>();
        edge_cases::<f64>();
    });
}
