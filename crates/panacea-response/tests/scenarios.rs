//! Named, matched exposure paths through the public response adapter.
use aequitas::systems::si::quantities::Time;
use eunomia::RealField;
use panacea_core::pd::{CellKillAgent, CellKillFit, ScenarioSetError};
use panacea_response::{DirectCellKill, ResponseScenarios, SampleFailure, ScenarioResponseError};
use proptest::prelude::*;
use tracing::info_span;
#[path = "common/interval.rs"]
mod fixture;
#[path = "../../panacea-core/tests/common/trace.rs"]
mod trace;

#[path = "common/scenario.rs"]
mod inputs;
use inputs::{pk, scenario, tracer};

fn crossing<T: RealField>() {
    let assay = fixture::assay();
    let one = T::ONE;
    let (fits, fast, slow, times) = info_span!("arrange").in_scope(|| {
        let fits = ["A", "B"].map(|name| CellKillFit {
            agent: CellKillAgent::Reported(name),
            ..fixture::fit(&assay, one, one, one)
        });
        let fast = [
            pk(one.scale_binary(3), T::from_f64(core::f64::consts::LN_2)),
            pk(one.scale_binary(-2), T::ZERO),
        ];
        let slow = [pk(one, T::ZERO), pk(one + one, T::ZERO)];
        (
            fits,
            fast,
            slow,
            [0, 2, 5].map(|i| Time::from_base(T::from_integer(i))),
        )
    });
    let models = fits.each_ref().map(|f| DirectCellKill::new(f).unwrap());
    let a = [tracer("A", &fast[0]), tracer("B", &fast[1])];
    let b = [tracer("A", &slow[0]), tracer("B", &slow[1])];
    let scenarios = [scenario("fast", &a, &times), scenario("steady", &b, &times)];
    let set = info_span!("act").in_scope(|| ResponseScenarios::new(&models, &scenarios).unwrap());
    info_span!("assert").in_scope(|| {
        let mut changes = [T::ZERO; 2];
        assert_eq!(set.trajectories().len(), 2);
        for (s, path) in set.trajectories().enumerate() {
            assert!(core::ptr::eq(path.scenario(), &scenarios[s]));
            let mut values = [T::ZERO; 3];
            assert_eq!(path.samples().len(), 3);
            for result in path.samples().rev() {
                let point = result.unwrap();
                let sample = point.sample;
                assert!(core::ptr::eq(point.scenario, &scenarios[s]));
                assert!(core::ptr::eq(
                    sample.course.exposure(),
                    &scenarios[s].course
                ));
                let j = sample.index;
                assert_eq!(sample.elapsed, times[j]);
                let (n, d) = if s == 0 {
                    [(41, 45), (11, 15), (9, 25)][j]
                } else {
                    (5, 6)
                };
                let expected = T::from_integer(n) / T::from_integer(d);
                values[j] = sample.fraction_killed.into_base();
                assert!((values[j] - expected).abs() <= T::from_integer(16) * T::EPSILON);
            }
            changes[s] = values[0] - values[2];
        }
        assert!(changes[0] > one.scale_binary(-1));
        assert_eq!(changes[1], T::ZERO);
        let bands = set.envelopes().collect::<Result<Vec<_>, _>>().unwrap();
        assert_eq!(bands.len(), 3);
        for (j, band) in bands.iter().enumerate() {
            assert_eq!((band.index, band.elapsed), (j, times[j]));
            let ids = if j == 0 {
                ["steady", "fast"]
            } else {
                ["fast", "steady"]
            };
            assert_eq!(
                [band.fraction_killed.min_id, band.fraction_killed.max_id],
                ids
            );
            let (n, d) = [(41, 45), (11, 15), (9, 25)][j];
            for (num, den) in [(n, d), (5, 6)] {
                assert!(
                    band.lower
                        .into_base()
                        .scalar_fmadd(T::from_integer(den), -T::from_integer(num))
                        <= T::ZERO
                );
                assert!(
                    band.upper
                        .into_base()
                        .scalar_fmadd(T::from_integer(den), -T::from_integer(num))
                        >= T::ZERO
                );
            }
            assert!(band.upper.into_base() < T::from_f64(0.95));
            assert_eq!(band.concentrations[1].max_id, "steady");
            assert_eq!(band.concentrations[1].min_id, "fast");
            assert_eq!(band.concentrations[1].min.into_base(), one.scale_binary(-2));
            assert_eq!(band.concentrations[1].max.into_base(), one + one);
        }
        let spliced =
            bands[0].fraction_killed.max.into_base() - bands[2].fraction_killed.max.into_base();
        assert!(changes[1] < spliced && spliced < changes[0]);
        let decline = set.maximum_decline(0, 2).unwrap();
        assert_eq!((decline.scenario_id, decline.indices), ("fast", [0, 2]));
        assert_eq!(decline.decline.into_base(), changes[0]);
        assert!(decline.lower.into_base() > spliced);
        let paired = set.paired_change(0, 2).unwrap();
        assert_eq!(paired.indices, [0, 2]);
        assert_eq!(paired.offsets, [times[0], times[2]]);
        assert_eq!(paired.change.min_id, "fast");
        assert_eq!(paired.change.max_id, "steady");
        assert_eq!(paired.change.min.into_base(), -changes[0]);
        assert_eq!(paired.change.max.into_base(), T::ZERO);
        assert_eq!(paired.upper.into_base(), T::ZERO);
        assert!(
            paired
                .lower
                .into_base()
                .scalar_fmadd(T::from_integer(225), T::from_integer(124))
                <= T::ZERO
        );
        let reverse = set.paired_change(2, 0).unwrap();
        assert_eq!(reverse.upper.into_base(), -paired.lower.into_base());
        assert_eq!(reverse.change.max_id, "fast");
        let same = set.paired_change(2, 2).unwrap();
        assert_eq!(
            (same.lower.into_base(), same.upper.into_base()),
            (T::ZERO, T::ZERO)
        );
        assert_eq!((same.change.min_id, same.change.max_id), ("fast", "fast"));
    });
}

#[test]
fn crossing_envelope_is_not_an_attainable_trajectory() {
    trace::traced(|| {
        crossing::<f32>();
        crossing::<f64>();
    });
}

// For c = a / 2^(rt), the single-agent survival count is 2^(rt)
// among a + 2^(rt) outcomes. No provider or exponential in this oracle.
fn generated<T: RealField>(choices: [[(i64, i64); 2]; 3], scale: i32) {
    let assay = fixture::assay();
    let unit = T::ONE.scale_binary(scale);
    let (models_pk, fits, times) = info_span!("arrange", ?choices, scale).in_scope(|| {
        let models_pk = choices.map(|row| {
            row.map(|(a, r)| {
                pk(
                    unit * T::from_integer(a),
                    T::from_integer(r) * T::from_f64(core::f64::consts::LN_2),
                )
            })
        });
        let fits = ["A", "B"].map(|name| CellKillFit {
            agent: CellKillAgent::Reported(name),
            ..fixture::fit(&assay, unit, T::ONE, T::ONE)
        });
        (
            models_pk,
            fits,
            [0, 1, 3, 4].map(|i| Time::from_base(T::from_integer(i))),
        )
    });
    let models = fits.each_ref().map(|f| DirectCellKill::new(f).unwrap());
    let rows = models_pk
        .each_ref()
        .map(|pair| [tracer("A", &pair[0]), tracer("B", &pair[1])]);
    let scenarios = ["red", "blue", "gold"];
    let inputs = core::array::from_fn::<_, 3, _>(|i| scenario(scenarios[i], &rows[i], &times));
    let set = info_span!("act").in_scope(|| ResponseScenarios::new(&models, &inputs).unwrap());
    info_span!("assert").in_scope(|| {
        for (j, t) in [0, 1, 3, 4].into_iter().enumerate() {
            let band = set.envelopes().nth(j).unwrap().unwrap();
            for id in [band.fraction_killed.min_id, band.fraction_killed.max_id] {
                assert!(scenarios.contains(&id));
            }
            let mut lo = T::ONE;
            let mut hi = T::ZERO;
            let budget = T::from_integer(32) * T::EPSILON;
            for (s, path) in set.trajectories().enumerate() {
                let point = path.samples().nth(j).unwrap().unwrap();
                assert_eq!(point.scenario.id, scenarios[s]);
                let [(a, x), (b, y)] = choices[s].map(|(a, r)| (a, 1_i64 << (r * t)));
                for (agent, (num, den)) in [(a, x), (b, y)].into_iter().enumerate() {
                    let expected = unit * T::from_integer(num) / T::from_integer(den);
                    let c = point.sample.monotherapies[agent].concentration.unwrap();
                    assert!(
                        (c.into_base() - expected).abs()
                            <= T::from_integer(8) * T::EPSILON * expected
                    );
                    let range = band.concentrations[agent];
                    assert!(range.min <= c && c <= range.max);
                    if range.min_id == point.scenario.id {
                        assert_eq!(range.min, c);
                    }
                    if range.max_id == point.scenario.id {
                        assert_eq!(range.max, c);
                    }
                }
                let total = (a + x) * (b + y);
                let n = total - x * y;
                let target = T::from_integer(n) / T::from_integer(total);
                let p = point.sample.fraction_killed.into_base();
                assert!((p - target).abs() <= budget);
                assert!(
                    band.lower
                        .into_base()
                        .scalar_fmadd(T::from_integer(total), -T::from_integer(n))
                        <= T::ZERO
                );
                assert!(
                    band.upper
                        .into_base()
                        .scalar_fmadd(T::from_integer(total), -T::from_integer(n))
                        >= T::ZERO
                );
                lo = lo.min(target);
                hi = hi.max(target);
                if band.fraction_killed.min_id == scenarios[s] {
                    assert_eq!(p, band.fraction_killed.min.into_base());
                }
                if band.fraction_killed.max_id == scenarios[s] {
                    assert_eq!(p, band.fraction_killed.max.into_base());
                }
            }
            assert!((band.fraction_killed.min.into_base() - lo).abs() <= budget);
            assert!((band.fraction_killed.max.into_base() - hi).abs() <= budget);
            assert!(lo - band.lower.into_base() <= budget + budget);
            assert!(band.upper.into_base() - hi <= budget + budget);
        }
    });
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases:256, rng_seed:proptest::test_runner::RngSeed::Fixed(0xEC50_0010),
        failure_persistence:None,..ProptestConfig::default()
    })]
    #[test]
    fn matched_pairs_against_integer_outcome_counts(
        choices in prop::array::uniform3(prop::array::uniform2((0_i64..=8,0_i64..=2))),
        scale in -96_i32..=96
    ){
        trace::traced(||{generated::<f32>(choices,scale);generated::<f64>(choices,scale);});
    }
}

#[test]
fn a_late_failure_cannot_silently_narrow_the_envelope() {
    trace::traced(|| {
        let assay = fixture::assay();
        let (fit, stable, fading, times) = info_span!("arrange").in_scope(|| {
            (
                fixture::fit(&assay, 1., 1., 1.),
                pk(1., 0.),
                pk(1., 1.),
                [0., 1., 4096.].map(Time::from_base),
            )
        });
        let models = [DirectCellKill::new(&fit).unwrap()];
        let a = [tracer("A", &stable)];
        let b = [tracer("A", &fading)];
        let rows = [
            scenario("reference", &a, &times),
            scenario("decay", &b, &times),
        ];
        let set = info_span!("act").in_scope(|| ResponseScenarios::new(&models, &rows).unwrap());
        info_span!("assert").in_scope(|| {
            let mut bands = set.envelopes();
            let e = bands.next_back().unwrap().unwrap_err();
            assert_eq!(e.id, "decay");
            use panacea_response::PairedChangeError;
            assert_eq!(
                set.paired_change(0, 2).unwrap_err(),
                PairedChangeError::Sample(e)
            );
            assert_eq!(
                set.paired_change(2, 2).unwrap_err(),
                PairedChangeError::Sample(e)
            );
            assert_eq!(
                set.paired_change(2, usize::MAX).unwrap_err(),
                PairedChangeError::Index {
                    index: usize::MAX,
                    len: 3
                }
            );
            assert_eq!(set.paired_change(0, 1).unwrap().change.min_id, "decay");
            assert_eq!(
                (e.source.index, e.source.agent, e.source.elapsed),
                (2, 0, times[2])
            );
            assert_eq!(e.source.source, SampleFailure::UnresolvedConcentration);
            assert_eq!(
                set.trajectories()
                    .last()
                    .unwrap()
                    .samples()
                    .next_back()
                    .unwrap()
                    .unwrap_err(),
                e
            );
            let tie = bands.next().unwrap().unwrap();
            assert_eq!(tie.fraction_killed.min_id, "reference");
            assert_eq!(tie.fraction_killed.max_id, "reference");
            let middle = bands.next().unwrap().unwrap();
            assert_eq!(middle.fraction_killed.min_id, "decay");
            let reversed = [rows[1], rows[0]];
            let swapped = ResponseScenarios::new(&models, &reversed).unwrap();
            let mut swapped_bands = swapped.envelopes();
            assert_eq!(
                swapped_bands
                    .next()
                    .unwrap()
                    .unwrap()
                    .fraction_killed
                    .max_id,
                "decay"
            );
            assert_eq!(
                swapped_bands.next().unwrap().unwrap().fraction_killed,
                middle.fraction_killed
            );
            assert_eq!(
                ResponseScenarios::new(&models, &[rows[0], rows[1], rows[0]]).unwrap_err(),
                ScenarioResponseError::Set(ScenarioSetError::DuplicateId {
                    first: 0,
                    repeated: 2
                })
            );
            let foreign = [tracer("B", &stable)];
            assert!(matches!(
                ResponseScenarios::new(&models, &[scenario("other", &foreign, &times)]),
                Err(ScenarioResponseError::Fit(_))
            ));
            let single = ResponseScenarios::new(&models, &rows[..1]).unwrap();
            let band = single.envelopes().next().unwrap().unwrap();
            let interval = fixture::exposure(1., 1.);
            let direct = models[0].predict_interval(&interval).unwrap();
            assert_eq!((band.lower, band.upper), (direct.lower, direct.upper));
        });
    });
}

fn tiny<T: RealField>() {
    let assay = fixture::assay();
    let p = T::EPSILON * T::EPSILON;
    let (fits, active, control) = info_span!("arrange").in_scope(|| {
        let fits = ["A", "B"].map(|name| CellKillFit {
            agent: CellKillAgent::Reported(name),
            ..fixture::fit(&assay, T::ONE, T::ONE, p + p)
        });
        (fits, pk(T::ONE, T::ZERO), pk(T::ZERO, T::ZERO))
    });
    let models = fits.each_ref().map(|f| DirectCellKill::new(f).unwrap());
    let times = [T::ZERO, T::ONE].map(Time::from_base);
    let both = [tracer("A", &active), tracer("B", &active)];
    let one = [tracer("A", &active), tracer("B", &control)];
    let rows = [
        scenario("both", &both, &times),
        scenario("one", &one, &times),
    ];
    let set = info_span!("act").in_scope(|| ResponseScenarios::new(&models, &rows).unwrap());
    info_span!("assert").in_scope(|| {
        for band in set.envelopes() {
            let band = band.unwrap();
            assert_eq!(band.fraction_killed.min.into_base(), p);
            assert_eq!(band.fraction_killed.max.into_base(), p + p);
            assert_eq!(band.fraction_killed.max_id, "both");
            // The exact maximum is 2p-p². Fused pair composition
            // retains that effect even when 1-p rounds to one.
            assert_eq!(band.lower.into_base(), p);
            assert!(
                band.upper.into_base() >= p + p && band.upper.into_base() < T::from_integer(3) * p
            );
        }
    });
}

#[test]
fn tiny_scenario_responses_remain_distinct() {
    trace::traced(|| {
        tiny::<f32>();
        tiny::<f64>();
    });
}
