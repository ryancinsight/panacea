//! Compare the streaming result with every strict pair in every window.
use super::{CLOCK, exact, fixture, pk, scenario, trace, tracer, with_paths};
use aequitas::systems::si::quantities::Time;
use eunomia::RealField;
use panacea_response::{DeclineError, DirectCellKill, ResponseScenarios};
use proptest::prelude::*;
use std::{
    future::Future,
    num::NonZeroUsize,
    pin::pin,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    task::{Context, Poll, Wake, Waker},
};
use tracing::info_span;

#[derive(Default)]
struct Wakes(AtomicUsize);

impl Wake for Wakes {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

fn drive<F: Future>(future: F, yields: usize) -> F::Output {
    let mut future = pin!(future);
    let wakes = Arc::new(Wakes::default());
    let waker = Waker::from(Arc::clone(&wakes));
    let mut cx = Context::from_waker(&waker);
    for expected in 1..=yields {
        assert!(future.as_mut().poll(&mut cx).is_pending());
        assert_eq!(wakes.0.load(Ordering::Relaxed), expected);
    }
    let Poll::Ready(output) = future.as_mut().poll(&mut cx) else {
        panic!("exceeded sample budget")
    };
    assert_eq!(wakes.0.load(Ordering::Relaxed), yields);
    output
}

fn exhaustive<T: RealField>(choices: [[(i64, i64); 2]; 3], scale: i32, first: usize, last: usize) {
    with_paths::<T>(choices, scale, |set, times| {
        let result =
            info_span!("act", first, last).in_scope(|| set.maximum_decline(first, last).unwrap());
        info_span!("assert").in_scope(|| {
            #[cfg(feature = "stages")]
            super::stages::compare(set, first, last, 2);
            // Five steps cross a trajectory boundary for every window.
            let budget = NonZeroUsize::new(5).unwrap();
            let cooperative = set.cooperative(budget).maximum_decline(first, last);
            assert_eq!(
                drive(cooperative, 3 * (last - first + 1) / budget.get()),
                Ok(result)
            );
            let mut winner = None;
            let (mut lo, mut hi) = (T::ZERO, T::ZERO);
            let mut rational = (0_i64, 1_i64);
            for (path, choice) in set.trajectories().zip(choices) {
                let single = path.maximum_decline(first, last).unwrap();
                let mut samples = path.samples();
                let values = CLOCK.map(|_| {
                    samples
                        .next()
                        .unwrap()
                        .unwrap()
                        .sample
                        .fraction_killed
                        .into_base()
                });
                let (mut row_lo, mut row_hi) = (T::ZERO, T::ZERO);
                let mut best = None;
                let mut target = (0_i64, 1_i64);
                for j in first + 1..=last {
                    for i in first..j {
                        // Integer outcome counts, no provider, PK or floating-point subtraction.
                        let (a, b) = exact(choice, CLOCK[i]);
                        let (c, d) = exact(choice, CLOCK[j]);
                        let (n, m) = (a * d - c * b, b * d);
                        if n * target.1 > target.0 * m {
                            target = (n, m);
                        }
                        // Exhaust all pairs with the public reverse signed change.
                        let pair = path.paired_change(j, i).unwrap();
                        row_lo = row_lo.max(pair.lower.into_base());
                        row_hi = row_hi.max(pair.upper.into_base());
                        let drop = (values[i] - values[j]).max(T::ZERO);
                        if best.is_none_or(|(prev, [k, l]): (T, [usize; 2])| {
                            drop > prev || (drop == prev && j == l && values[i] > values[k])
                        }) {
                            best = Some((drop, [i, j]));
                        }
                    }
                }
                let (value, indices) = best.unwrap();
                assert_eq!(single.scenario_id, path.scenario().id);
                assert_eq!(single.indices, indices);
                assert_eq!(single.offsets, indices.map(|i| times[i]));
                assert_eq!(single.decline.into_base(), value);
                assert_eq!(
                    (single.lower.into_base(), single.upper.into_base()),
                    (row_lo, row_hi)
                );
                check_reference(value, row_lo, row_hi, target);
                if target.0 * rational.1 > rational.0 * target.1 {
                    rational = target;
                }
                if winner.is_none_or(|(prev, _, _)| value > prev) {
                    winner = Some((value, indices, path.scenario().id));
                }
                lo = lo.max(row_lo);
                hi = hi.max(row_hi);
            }
            let (value, indices, id) = winner.unwrap();
            assert_eq!(result.window, [first, last]);
            assert_eq!(
                (
                    result.decline.into_base(),
                    result.indices,
                    result.scenario_id
                ),
                (value, indices, id)
            );
            assert_eq!(result.offsets, indices.map(|i| times[i]));
            assert_eq!(
                (result.lower.into_base(), result.upper.into_base()),
                (lo, hi)
            );
            check_reference(value, lo, hi, rational);
        });
    });
}

fn check_reference<T: RealField>(native: T, lo: T, hi: T, (n, m): (i64, i64)) {
    let (n, m) = (T::from_integer(n), T::from_integer(m));
    assert!(lo.scalar_fmadd(m, -n) <= T::ZERO && hi.scalar_fmadd(m, -n) >= T::ZERO);
    assert!(T::ZERO <= lo && lo <= native && native <= hi && hi <= T::ONE);
    let target = n / m;
    assert!((native - target).abs() <= T::from_integer(64) * T::EPSILON);
    let budget = T::from_integer(128) * T::EPSILON;
    assert!(target - lo <= budget && hi - target <= budget);
}

proptest! {
    #![proptest_config(ProptestConfig{cases:256,rng_seed:proptest::test_runner::RngSeed::Fixed(0xEC50_0012),failure_persistence:None,..ProptestConfig::default()})]
    #[test]
    fn window_matches_exhaustive_outcome_counts(choices in prop::array::uniform3(prop::array::uniform2((0_i64..=4,0_i64..=1))),scale in -96_i32..=96){
        trace::traced(||{
            for last in 1..CLOCK.len(){
                for first in 0..last{
                    exhaustive::<f32>(choices,scale,first,last);
                    exhaustive::<f64>(choices,scale,first,last);
                }
            }
        });
    }
}

fn boundaries<T: RealField>() {
    let assay = fixture::assay();
    let one = T::ONE;
    let (fit, static_pk, decay, times) = info_span!("arrange").in_scope(|| {
        (
            fixture::fit(&assay, one, one, one),
            pk(one + one, T::ZERO),
            pk(one, one),
            [
                T::ZERO,
                T::EPSILON,
                T::EPSILON + T::EPSILON,
                one,
                T::from_integer(4096),
            ]
            .map(Time::from_base),
        )
    });
    let models = [DirectCellKill::new(&fit).unwrap()];
    let a = [tracer("A", &static_pk)];
    let b = [tracer("A", &decay)];
    let rows = [
        scenario("flat", &a, &times),
        scenario("first", &b, &times),
        scenario("tie", &b, &times),
    ];
    let set = ResponseScenarios::new(&models, &rows).unwrap();
    let (flat, near, span, failure) = info_span!("act").in_scope(|| {
        (
            set.trajectories()
                .next()
                .unwrap()
                .maximum_decline(1, 4)
                .unwrap(),
            set.maximum_decline(0, 2).unwrap(),
            set.maximum_decline(0, 3).unwrap(),
            set.maximum_decline(0, 4).unwrap_err(),
        )
    });
    info_span!("assert").in_scope(|| {
        let bounded = set.cooperative(NonZeroUsize::MIN);
        // The second scenario fails at offset four after nine successes.
        assert_eq!(drive(bounded.maximum_decline(0, 4), 9), Err(failure));
        let whole_path = set.cooperative(NonZeroUsize::new(5).unwrap());
        // A failed last sample must not yield for an incomplete budget.
        assert_eq!(drive(whole_path.maximum_decline(0, 4), 1), Err(failure));
        assert_eq!(drive(bounded.maximum_decline(0, 3), 12), Ok(span));
        for (i, j) in [(3, 1), (2, 2), (usize::MAX, 3), (0, 5)] {
            assert_eq!(
                drive(bounded.maximum_decline(i, j), 0),
                set.maximum_decline(i, j)
            );
        }
        assert_eq!((flat.indices, flat.scenario_id), ([1, 2], "flat"));
        assert_eq!(
            (flat.lower.into_base(), flat.upper.into_base()),
            (T::ZERO, T::ZERO)
        );
        let path = set.trajectories().nth(1).unwrap();
        let inside = path.paired_change(2, 1).unwrap();
        assert!(inside.upper > path.paired_change(2, 0).unwrap().upper);
        assert_eq!(near.upper, inside.upper);
        assert_eq!((span.scenario_id, span.indices), ("first", [0, 3]));
        assert_eq!(span.decline, path.paired_change(3, 0).unwrap().change.max);
        let error = path.samples().next_back().unwrap().unwrap_err();
        assert_eq!(failure, DeclineError::Sample(error));
        assert_eq!(
            set.maximum_decline(4, usize::MAX).unwrap_err(),
            DeclineError::Index {
                index: usize::MAX,
                len: 5
            }
        );
        assert_eq!(
            set.maximum_decline(5, 7).unwrap_err(),
            DeclineError::Index { index: 5, len: 5 }
        );
        for (first, last) in [(4, 4), (3, 1)] {
            assert_eq!(
                set.maximum_decline(first, last).unwrap_err(),
                DeclineError::InvalidWindow { first, last }
            );
        }
    });
}
#[test]
fn interior_bounds_plateaus_ties_and_failures() {
    trace::traced(|| {
        boundaries::<f32>();
        boundaries::<f64>();
    });
}

fn rounded<T: RealField>() {
    let assay = fixture::assay();
    let one = T::ONE;
    let eps = T::EPSILON;
    let (fit, model, times) = info_span!("arrange").in_scope(|| {
        (
            fixture::fit(&assay, one, one, one),
            pk(one, one),
            [
                T::ZERO,
                eps,
                eps + eps * eps,
                T::from_integer(64),
                T::from_integer(70),
                T::from_integer(4096),
                T::from_integer(8192),
            ]
            .map(Time::from_base),
        )
    });
    let tracers = [tracer("A", &model)];
    let models = [DirectCellKill::new(&fit).unwrap()];
    let rows = [scenario("rounded", &tracers, &times)];
    let set = ResponseScenarios::new(&models, &rows).unwrap();
    let path = set.trajectories().next().unwrap();
    let (near, tie, failure) = info_span!("act").in_scope(|| {
        (
            path.maximum_decline(0, 2).unwrap(),
            set.maximum_decline(0, 4).unwrap(),
            set.maximum_decline(0, 6).unwrap_err(),
        )
    });
    info_span!("assert").in_scope(|| {
        // Adjacent offsets at epsilon give the same represented concentration.
        let mut samples = path
            .samples()
            .skip(1)
            .map(|point| point.unwrap().sample.monotherapies[0]);
        let earlier = samples.next().unwrap().concentration.unwrap();
        let later = samples.next().unwrap().concentration.unwrap();
        assert_eq!(earlier, later);
        assert!(earlier.into_base() < one);
        assert_eq!(path.paired_change(2, 1).unwrap().upper.into_base(), T::ZERO);
        assert_eq!(near.upper, path.paired_change(1, 0).unwrap().upper);
        assert!(near.upper.into_base() > T::ZERO);
        // At 64 and 70 seconds the distinct positive tails are both below
        // half a downward ulp at 1/2, so the first rounded maximum wins.
        let a = samples.next().unwrap().fraction_killed.into_base();
        let b = samples.next().unwrap().fraction_killed.into_base();
        assert!(a > b && b > T::ZERO && a < eps.scale_binary(-3));
        assert_eq!(tie.decline.into_base(), one.scale_binary(-1));
        assert_eq!(tie.indices, [0, 3]);
        assert_eq!(tie.offsets, [times[0], times[3]]);
        let first_failure = path.samples().nth(5).unwrap().unwrap_err();
        assert_eq!(first_failure.source.index, 5);
        assert_eq!(failure, DeclineError::Sample(first_failure));
    });
}

#[test]
fn repeated_inputs_positive_ties_and_first_interior_failure() {
    trace::traced(|| {
        rounded::<f32>();
        rounded::<f64>();
    });
}

// At the first two offsets c > 2/ε so 1+1/c rounds to one in the unit fit.
// The native tie belongs to the first path. Only the second path's
// represented concentrations differ, so it supplies the upper bound.
fn saturated<T: RealField>() {
    let assay = fixture::assay();
    let one = T::ONE;
    let (fit, flat, high, times) = info_span!("arrange").in_scope(|| {
        (
            fixture::fit(&assay, one, one, one),
            pk(one, T::ZERO),
            pk(T::from_integer(8) / T::EPSILON, one),
            [T::ZERO, one, T::from_integer(64)].map(Time::from_base),
        )
    });
    let models = [DirectCellKill::new(&fit).unwrap()];
    let a = [tracer("A", &flat)];
    let b = [tracer("A", &high)];
    let rows = [
        scenario("flat", &a, &times),
        scenario("saturated", &b, &times),
    ];
    let set = ResponseScenarios::new(&models, &rows).unwrap();
    let result = info_span!("act").in_scope(|| set.maximum_decline(0, 1).unwrap());
    info_span!("assert").in_scope(|| {
        let tail = set.trajectories().next_back().unwrap();
        for sample in tail.samples().take(2) {
            assert_eq!(sample.unwrap().sample.fraction_killed.into_base(), one);
        }
        #[cfg(feature = "stages")]
        super::stages::compare(set, 0, 1, 2);
        let bound = tail.paired_change(1, 0).unwrap().upper;
        assert_eq!(result.scenario_id, "flat");
        assert_eq!(result.decline.into_base(), T::ZERO);
        assert_eq!(result.lower.into_base(), T::ZERO);
        assert!(bound.into_base() > T::ZERO);
        assert_eq!(result.upper, bound);
        // Once the tail resolves below the plateau, the earliest peak wins.
        let later = set.maximum_decline(0, 2).unwrap();
        assert_eq!(later.scenario_id, "saturated");
        assert_eq!(later.indices, [0, 2]);
        assert_eq!(later.decline, tail.paired_change(2, 0).unwrap().change.max);
        assert!(later.decline.into_base() > T::ZERO);
    });
}

#[test]
fn another_scenario_can_supply_the_upper_bound() {
    trace::traced(|| {
        saturated::<f32>();
        saturated::<f64>();
    });
}

fn controls<T: RealField>(positive_zero: impl Fn(T) -> bool) {
    with_paths::<T>([[(0, 1), (0, 0)]; 3], 0, |set, _| {
        let results = info_span!("act").in_scope(|| {
            [
                set.maximum_decline(0, 3).unwrap(),
                drive(set.cooperative(NonZeroUsize::MIN).maximum_decline(0, 3), 12).unwrap(),
            ]
        });
        info_span!("assert").in_scope(|| {
            #[cfg(feature = "stages")]
            super::stages::compare(set, 0, 3, 2);
            for row in results {
                assert!(
                    [row.decline, row.lower, row.upper]
                        .into_iter()
                        .all(|x| positive_zero(x.into_base()))
                );
                assert_eq!((row.scenario_id, row.indices), ("red", [0, 1]));
            }
        });
    });
}

#[test]
fn repeated_zero_controls_keep_positive_zero_endpoints() {
    trace::traced(|| {
        controls::<f32>(|x| x.to_bits() == 0);
        controls::<f64>(|x| x.to_bits() == 0);
    });
}

#[cfg(feature = "stages")]
#[test]
fn local_path_budget_wakes_and_restart_is_independent() {
    use panacea_response::stages::Local;
    trace::traced(|| {
        super::with_paths::<f64>([[(1, 1), (2, 0)]; 3], 0, |set, _| {
            let (expected, capacity) = info_span!("arrange").in_scope(|| {
                (
                    set.maximum_decline(0, 3).unwrap(),
                    NonZeroUsize::new(2).unwrap(),
                )
            });
            let query = || {
                set.staged(Local, capacity)
                    .maximum_decline(0, 3, NonZeroUsize::MIN)
            };
            let wakes = Arc::new(Wakes::default());
            info_span!("act").in_scope(|| {
                let waker = Waker::from(Arc::clone(&wakes));
                let mut cx = Context::from_waker(&waker);
                // The same source completes in one poll without a budget boundary.
                let mut full = pin!(set.staged(Local, capacity).maximum_decline(
                    0,
                    3,
                    NonZeroUsize::MAX
                ));
                let Poll::Ready(complete) = full.as_mut().poll(&mut cx) else {
                    panic!("unexpected yield before budget");
                };
                assert_eq!(complete.unwrap(), expected);
                wakes.0.store(0, Ordering::Relaxed);
                let mut partial = pin!(query());
                assert!(partial.as_mut().poll(&mut cx).is_pending());
            });
            info_span!("assert").in_scope(|| {
                assert!(wakes.0.load(Ordering::Relaxed) > 0);
                assert_eq!(futures_executor::block_on(query()).unwrap(), expected);
            });
        });
    });
}
