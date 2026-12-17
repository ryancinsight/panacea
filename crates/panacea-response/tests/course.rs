//! Time-indexed PK → fixed functional assay response.
use aequitas::{
    systems::si::{
        quantities::{AmountOfSubstance, FirstOrderRateConstant, MolarConcentration, Time, Volume},
        units::{Liter, MicromolePerLiter, Minute, Mole, PerMinute},
    },
    unit::{Prefixed, prefixes::Micro},
};
use asclepius::{ResponseError, ValueKind};
use eunomia::{RealField, UnitScalar};
use panacea_core::{
    EvidenceKind,
    pd::{CellKillAgent, CellKillFit, CourseError, ExposureCourse, TracerExposure},
    pk::{OneCompartment, PkError},
};
use panacea_response::{DirectCellKill, ResponseCourse, ResponseCourseError, SampleFailure};
use proptest::prelude::*;
use tracing::info_span;
#[path = "common/interval.rs"]
mod fixture;
#[path = "../../panacea-core/tests/common/mobi.rs"]
mod mobi;
#[path = "../../panacea-core/tests/common/trace.rs"]
mod trace;
use fixture::{assay, fit};

fn tracer<'a, T: RealField>(
    label: &'static str,
    model: &'a OneCompartment<T>,
) -> TracerExposure<'a, 'static, T> {
    TracerExposure {
        agent: CellKillAgent::Reported(label),
        source: "Integer odds reference",
        evidence: EvidenceKind::Assumed,
        model,
    }
}

fn compartment<T: RealField>(amount: T, volume: T, rate: T) -> OneCompartment<T> {
    OneCompartment::new(
        AmountOfSubstance::from_base(amount),
        Volume::from_base(volume),
        FirstOrderRateConstant::from_base(rate),
    )
    .unwrap()
}

fn replay<T: RealField + UnitScalar>() {
    let assay = panacea_core::pd::CellKillAssay {
        source: "MoBi simple, liver A with synthetic assay",
        ..assay()
    };
    let (rows, pk, f) = info_span!("arrange").in_scope(|| {
        let pk = OneCompartment::new(
            AmountOfSubstance::from_unit::<Prefixed<Micro, Mole>>(T::from_integer(30)),
            Volume::from_unit::<Liter>(T::from_integer(10)),
            FirstOrderRateConstant::from_unit::<PerMinute>(T::from_f64(0.01)),
        )
        .unwrap();
        let k = MolarConcentration::from_unit::<MicromolePerLiter>(T::ONE).into_base();
        (
            mobi::parse_capture(),
            pk,
            fit(&assay, k, T::from_integer(2), T::from_f64(0.75)),
        )
    });
    let times = rows.map(|row| Time::from_unit::<Minute>(T::from_f64(row[1])));
    let input = ExposureCourse {
        origin: horae::time::Instant::new(Time::from_base(T::ZERO)).unwrap(),
        tracers: &[TracerExposure {
            source: assay.source,
            ..tracer("A", &pk)
        }],
        offsets: &times,
    };
    let models = [DirectCellKill::new(&f).unwrap()];
    let course = info_span!("act").in_scope(|| ResponseCourse::new(&models, &input).unwrap());
    assert_eq!(course.samples().len(), rows.len());
    for (i, (sample, row)) in course.samples().zip(rows).enumerate() {
        let point = sample.unwrap();
        info_span!("assert", i).in_scope(|| {
            assert_eq!(point.index, i);
            assert_eq!(point.elapsed.into_base(), T::from_f64(60. * row[1]));
            assert!(core::ptr::eq(point.course.exposure(), &input));
            assert!(core::ptr::eq(point.course.models(), &models));
            let [obs] = point.monotherapies;
            assert_eq!(obs.evidence, EvidenceKind::Predicted);
            assert_eq!(obs.agent, f.agent);
            assert_eq!(obs.fraction_killed, point.fraction_killed);
            // The captured MoBi column is in µmol/L. The synthetic assay
            // has a midpoint of one in those units and a slope of two.
            let x = row[6];
            let expected_c = T::from_f64(x * 1e-3);
            let expected_p = T::from_f64(0.75 * x * x / (1.0 + x * x));
            let export = T::from_f64(f64::from(f32::EPSILON));
            let c = obs.concentration.unwrap().into_base();
            assert!(
                (c - expected_c).abs() <= (export + T::from_integer(8) * T::EPSILON) * expected_c
            );
            assert!(
                (obs.fraction_killed.into_base() - expected_p).abs()
                    <= export.scale_binary(-1) + T::from_integer(16) * T::EPSILON
            );
        });
    }
}

#[test]
fn matches_exported_mobi_clock_and_independent_response() {
    trace::traced(|| {
        replay::<f32>();
        replay::<f64>();
    });
}

// For t=2i and d=4^i, the two concentrations in midpoint units
// are 4/d and 2/sqrt(d). The kill counts are 3 and 2 out of d+4.
fn paired<T: RealField>(indices: &[u8], scale: i32) {
    let unit = T::ONE.scale_binary(scale);
    let one = T::ONE;
    let two = one + one;
    let k = T::from_f64(core::f64::consts::LN_2);
    let assay = assay();
    let (pk, fits, times) = info_span!("arrange", ?indices, scale).in_scope(|| {
        let pk = [
            compartment(unit.scale_binary(3), two, k),
            compartment(unit.scale_binary(2), one, k.scale_binary(-1)),
        ];
        let fits = [
            fit(&assay, unit, one, T::from_f64(0.75)),
            CellKillFit {
                agent: CellKillAgent::Reported("B"),
                ..fit(&assay, unit + unit, two, T::from_f64(0.5))
            },
        ];
        let times: Vec<_> = indices
            .iter()
            .map(|&i| Time::from_base(T::from_integer(i64::from(i) * 2)))
            .collect();
        (pk, fits, times)
    });
    let models = fits.each_ref().map(|f| DirectCellKill::new(f).unwrap());
    let input = ExposureCourse {
        origin: horae::time::Instant::new(Time::from_base(T::ZERO)).unwrap(),
        tracers: &[tracer("A", &pk[0]), tracer("B", &pk[1])],
        offsets: &times,
    };
    let course = info_span!("act").in_scope(|| ResponseCourse::new(&models, &input).unwrap());
    info_span!("assert").in_scope(|| {
        assert_eq!(course.samples().len(), indices.len());
        for (j, (forward, reverse)) in course.samples().zip(course.samples().rev()).enumerate() {
            let check = |sample: panacea_response::ResponseSample<'_, '_, T, 2>, index: usize| {
                assert_eq!(sample.index, index);
                assert_eq!(sample.elapsed, times[index]);
                let i = indices[index];
                let d = 1_i64 << (2 * i);
                let n = d + 4;
                let near = |actual: T, expected: T| {
                    assert!(
                        (actual - expected).abs() <= T::from_integer(64) * T::EPSILON * expected,
                        "{actual:?} vs {expected:?}"
                    );
                };
                for (agent, obs) in sample.monotherapies.iter().enumerate() {
                    assert_eq!(obs.agent, fits[agent].agent);
                    let shift = 2 - i32::from(i) * [2, 1][agent];
                    near(
                        obs.concentration.unwrap().into_base(),
                        unit.scale_binary(shift),
                    );
                    near(
                        obs.fraction_killed.into_base(),
                        T::from_integer([3, 2][agent]) / T::from_integer(n),
                    );
                }
                // 3(n−2) + 2(n−3) + 6 disjoint killed pairs.
                near(
                    sample.fraction_killed.into_base(),
                    T::from_integer(5 * n - 6) / T::from_integer(n * n),
                );
            };
            check(forward.unwrap(), j);
            check(reverse.unwrap(), indices.len() - 1 - j);
        }
    });
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        rng_seed: proptest::test_runner::RngSeed::Fixed(0xEC50_0009),
        failure_persistence:None,
        ..ProptestConfig::default()
    })]
    #[test]
    fn irregular_schedules_replay_absolute_times(
        ticks in prop::collection::btree_set(0u8..=5,1..=6),
        scale in -96_i32..=96
    ){
        trace::traced(||{
            let indices:Vec<_>=ticks.into_iter().collect();
            paired::<f32>(&indices,scale);
            paired::<f64>(&indices,scale);
        });
    }
}

#[test]
fn reject_incompatible_series_before_the_first_prediction() {
    trace::traced(|| {
        let assay = assay();
        let other = panacea_core::pd::CellKillAssay {
            control_basis: "other",
            ..assay
        };
        let (pk, a, b) = info_span!("arrange").in_scope(|| {
            (
                compartment(1., 1., 1.),
                fit(&assay, 1., 1., 1.),
                CellKillFit {
                    agent: CellKillAgent::Reported("B"),
                    ..fit(&assay, 2., 2., 0.75)
                },
            )
        });
        let models = [&a, &b].map(|f| DirectCellKill::new(f).unwrap());
        let input = ExposureCourse {
            origin: horae::time::Instant::new(Time::from_base(0.)).unwrap(),
            tracers: &[tracer("A", &pk), tracer("B", &pk)],
            offsets: &[Time::from_base(1.), Time::from_base(3.)],
        };
        let bad = ExposureCourse {
            offsets: &[
                Time::from_base(1.),
                Time::from_base(3.),
                Time::from_base(3.),
            ],
            ..input
        };
        let err = info_span!("act").in_scope(|| ResponseCourse::new(&models, &bad).unwrap_err());
        info_span!("assert").in_scope(|| {
            assert_eq!(
                err,
                ResponseCourseError::Exposure(CourseError::UnorderedTime { index: 2 })
            );
            let mixed = CellKillFit { assay: &other, ..b };
            let foreign = TracerExposure {
                source: "another assay",
                ..input.tracers[1]
            };
            assert_eq!(
                ResponseCourse::new(&[models[0], DirectCellKill::new(&mixed).unwrap()], &input)
                    .unwrap_err(),
                ResponseCourseError::AssayMismatch { agent: 1 }
            );
            assert_eq!(
                ResponseCourse::new(&[models[1], models[0]], &input).unwrap_err(),
                ResponseCourseError::AgentMismatch { agent: 0 }
            );
            assert_eq!(
                ResponseCourse::new(
                    &models,
                    &ExposureCourse {
                        tracers: &[input.tracers[0], foreign],
                        ..input
                    }
                )
                .unwrap_err(),
                ResponseCourseError::AgentMismatch { agent: 1 }
            );
        });
    });
}

fn extremes<T: RealField>(least: T) {
    let assay = assay();
    let one = T::ONE;
    let zero = T::ZERO;
    let max = T::max_value();
    let (a, b, pk) = info_span!("arrange").in_scope(|| {
        (
            fit(&assay, one, one, one),
            CellKillFit {
                agent: CellKillAgent::Reported("B"),
                ..fit(&assay, one, one + one, one)
            },
            [
                compartment(zero, one, one),
                compartment(one, one, one),
                compartment(least, one, zero),
                compartment(max, one.scale_binary(-1), one),
            ],
        )
    });
    let models = [&a, &b].map(|f| DirectCellKill::new(f).unwrap());
    let times = [zero, one, T::from_integer(4096)].map(Time::from_base);
    for (j, index, source) in [
        (1, 2, SampleFailure::UnresolvedConcentration),
        (
            2,
            0,
            SampleFailure::Response(ResponseError::UnresolvedPositive {
                kind: ValueKind::Probability,
            }),
        ),
        (
            3,
            0,
            SampleFailure::Pharmacokinetics(PkError::ConcentrationOutOfRange),
        ),
    ] {
        let input = ExposureCourse {
            origin: horae::time::Instant::new(Time::from_base(T::ZERO)).unwrap(),
            tracers: &[tracer("A", &pk[0]), tracer("B", &pk[j])],
            offsets: &times,
        };
        let course =
            info_span!("act", j).in_scope(|| ResponseCourse::new(&models, &input).unwrap());
        info_span!("assert").in_scope(|| {
            let mut samples = course.samples();
            let error = samples.nth(index).unwrap().unwrap_err();
            assert_eq!(
                (error.index, error.elapsed, error.agent, error.source),
                (index, times[index], 1, source)
            );
            if j == 3 {
                let after = samples.next().unwrap().unwrap();
                assert_eq!(after.index, 1);
                assert_eq!(after.fraction_killed.into_base(), one);
            }
            if j == 1 {
                let first = course.samples().next().unwrap().unwrap();
                assert_eq!(first.monotherapies[0].fraction_killed.into_base(), zero);
                assert_eq!(first.fraction_killed.into_base(), one.scale_binary(-1));
            }
        });
    }
}

#[test]
fn loss_of_resolution_is_indexed_and_does_not_change_other_samples() {
    trace::traced(|| {
        extremes(f32::from_bits(1));
        extremes(f64::from_bits(1));
    });
}

#[test]
fn three_tracers_agree_with_matched_point_domains_at_adjacent_times() {
    use panacea_core::pd::{CellKillExposure, ExposureDomain, JointExposure};
    use panacea_response::BlissInterval;
    trace::traced(|| {
        let assay = assay();
        let (pk, fits, times) = info_span!("arrange").in_scope(|| {
            let pk = [
                compartment(3., 1., 0.25),
                compartment(2., 4., 0.125),
                compartment(4., 1., 0.),
            ];
            let fits = ["A", "B", "C"].map(|name| CellKillFit {
                agent: CellKillAgent::Reported(name),
                ..fit(&assay, 1., 1., 1.)
            });
            (
                pk,
                fits,
                [1., 1.0_f64.next_up(), 4., 8.].map(Time::from_base),
            )
        });
        let models = fits.each_ref().map(|f| DirectCellKill::new(f).unwrap());
        let input = ExposureCourse {
            origin: horae::time::Instant::new(Time::from_base(0.)).unwrap(),
            tracers: &[
                tracer("A", &pk[0]),
                tracer("B", &pk[1]),
                tracer("C", &pk[2]),
            ],
            offsets: &times,
        };
        let points = info_span!("act").in_scope(|| {
            ResponseCourse::new(&models, &input)
                .unwrap()
                .samples()
                .collect::<Result<Vec<_>, _>>()
                .unwrap()
        });
        info_span!("assert").in_scope(|| {
            assert_eq!(points.len(), times.len());
            for (point, time) in points.iter().zip(times) {
                assert_eq!(point.elapsed, time);
                let marginals = core::array::from_fn(|i| {
                    let c = pk[i].at(time).unwrap().concentration.into_base();
                    CellKillExposure {
                        agent: fits[i].agent,
                        ..fixture::exposure(c, c)
                    }
                });
                let domain = JointExposure {
                    marginals: &marginals,
                    domain: ExposureDomain::Cartesian,
                    source: "Simultaneous tracer predictions",
                    evidence: EvidenceKind::Predicted,
                };
                let band = BlissInterval::predict(&models, &domain).unwrap();
                assert_eq!(band.corner_extrema, [point.fraction_killed; 2]);
            }
        });
    });
}

fn small_effects<T: RealField>(k: i32, a: i64, b: i64) {
    use panacea_core::pd::{CellKillExposure, CellKillPanel, ExposureDomain, JointExposure};
    use panacea_response::{BlissInterval, expected_kill};

    let assay = assay();
    let (pk, fits, marginals, effects, expected) = info_span!("arrange", k, a, b).in_scope(|| {
        // At EC50 each effect is exactly half its ceiling. Of D² independent
        // outcomes, aD die from A and (D-a)b more die from B. Round the
        // integer count once, then scale by an exact power of two.
        let d = 1_i64 << k;
        let killed = a * d + (d - a) * b;
        let expected = T::from_integer(killed).scale_binary(-2 * k);
        let effects = [a, b].map(|n| T::from_integer(n).scale_binary(-k));
        let one = T::ONE;
        let pk = compartment(one, one, T::ZERO);
        let agents = ["A", "B"].map(CellKillAgent::Reported);
        let fits = core::array::from_fn(|i| CellKillFit {
            agent: agents[i],
            ..fit(&assay, one, one, effects[i] + effects[i])
        });
        let marginals = agents.map(|agent| CellKillExposure {
            agent,
            ..fixture::exposure(one, one)
        });
        (pk, fits, marginals, effects, expected)
    });
    let models = fits.each_ref().map(|f| DirectCellKill::new(f).unwrap());
    let input = ExposureCourse {
        origin: horae::time::Instant::new(Time::from_base(T::ZERO)).unwrap(),
        tracers: &[tracer("A", &pk), tracer("B", &pk)],
        offsets: &[Time::from_base(T::ZERO)],
    };
    let domain = JointExposure {
        marginals: &marginals,
        domain: ExposureDomain::Cartesian,
        source: assay.source,
        evidence: EvidenceKind::Assumed,
    };
    let (sample, band) = info_span!("act").in_scope(|| {
        let course = ResponseCourse::new(&models, &input).unwrap();
        (
            course.samples().next().unwrap().unwrap(),
            BlissInterval::predict(&models, &domain).unwrap(),
        )
    });
    let panel = CellKillPanel {
        assay: &assay,
        monotherapies: &sample.monotherapies,
    };
    let (core, adapter) =
        info_span!("act").in_scope(|| (panel.expected_kill(), expected_kill(&panel)));
    info_span!("assert", k, a, b).in_scope(|| {
        assert_eq!(
            sample.monotherapies.map(|r| r.fraction_killed.into_base()),
            effects
        );
        assert_eq!(sample.fraction_killed.into_base(), expected);
        assert_eq!(band.corner_extrema, [sample.fraction_killed; 2]);
        assert!(band.lower.into_base() <= expected && expected <= band.upper.into_base());
        assert_eq!(adapter.unwrap().into_base(), expected);
        assert_eq!(core.unwrap().into_base(), expected);
    });
}

#[test]
fn small_bliss_effects_match_integer_counts_across_public_routes() {
    trace::traced(|| {
        for (a, b) in [(1, 3), (3, 1)] {
            small_effects::<f32>(20, a, b);
            small_effects::<f64>(40, a, b);
        }
        // In both formats a separately rounded multiply followed by an
        // addition lands one ulp above the correctly rounded count.
        for (a, b) in [(17, 53), (53, 17)] {
            small_effects::<f32>(20, a, b);
            small_effects::<f64>(49, a, b);
        }
    });
}
