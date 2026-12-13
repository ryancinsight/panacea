//! Independent paired change oracle and continuous concentration boxes.
use aequitas::systems::si::quantities::{MolarConcentration, Time};
use eunomia::RealField;
use panacea_core::{
    ConcentrationUncertainty, EvidenceKind,
    pd::{CellKillAgent, CellKillExposure, CellKillFit, ExposurePair},
};
use panacea_response::{DirectCellKill, IntervalChange, ResponseScenarios};
use proptest::prelude::*;
use tracing::info_span;
#[path = "common/interval.rs"]
mod fixture;
#[path = "common/scenario.rs"]
mod inputs;
#[path = "../../panacea-core/tests/common/trace.rs"]
mod trace;
use inputs::{pk, scenario, tracer};

#[path = "paired_change/clock.rs"]
mod clock;
#[path = "paired_change/decline.rs"]
mod decline;

const IDS: [&str; 3] = ["red", "blue", "gold"];
const CLOCK: [i64; 4] = [0, 1, 3, 4];

fn exact(row: [(i64, i64); 2], time: i64) -> (i64, i64) {
    let [(a, x), (b, y)] = row.map(|(n, r)| (n, 1_i64 << (r * time)));
    let total = (a + x) * (b + y);
    (total - x * y, total)
}

fn with_paths<T: RealField>(
    choices: [[(i64, i64); 2]; 3],
    scale: i32,
    check: impl FnOnce(ResponseScenarios<'_, 'static, T, 2>, [Time<T>; 4]),
) {
    let assay = fixture::assay();
    let u = T::ONE.scale_binary(scale);

    let (fits, pk_rows, times) = info_span!("arrange", ?choices, scale).in_scope(|| {
        let fits = ["A", "B"].map(|id| CellKillFit {
            agent: CellKillAgent::Reported(id),
            ..fixture::fit(&assay, u, T::ONE, T::ONE)
        });
        let pk_rows = choices.map(|row| {
            row.map(|(a, k)| {
                pk(
                    u * T::from_integer(a),
                    T::from_integer(k) * T::from_f64(core::f64::consts::LN_2),
                )
            })
        });
        (
            fits,
            pk_rows,
            CLOCK.map(|t| Time::from_base(T::from_integer(t))),
        )
    });
    let models = fits.each_ref().map(|f| DirectCellKill::new(f).unwrap());
    let rows = pk_rows
        .each_ref()
        .map(|r| [tracer("A", &r[0]), tracer("B", &r[1])]);
    let scenarios = core::array::from_fn::<_, 3, _>(|i| scenario(IDS[i], &rows[i], &times));
    let set = ResponseScenarios::new(&models, &scenarios).unwrap();
    check(set, times);
}

fn paired<T: RealField>(choices: [[(i64, i64); 2]; 3], scale: i32, from: usize, to: usize) {
    with_paths::<T>(choices, scale, |set, _| {
        let result = info_span!("act", from, to).in_scope(|| set.paired_change(from, to).unwrap());
        info_span!("assert").in_scope(|| {
            let mut expected_min = T::ONE;
            let mut expected_max = -T::ONE;
            let mut native = [T::ZERO; 3];
            for (i, path) in set.trajectories().enumerate() {
                let (a, b) = exact(choices[i], CLOCK[from]);
                let (c, d) = exact(choices[i], CLOCK[to]);
                let (n, m) = (T::from_integer(c * b - a * d), T::from_integer(b * d));
                let single = path.paired_change(from, to).unwrap();
                let exact = n / m;
                for band in [single, result] {
                    assert!(band.lower.into_base().scalar_fmadd(m, -n) <= T::ZERO);
                    assert!(band.upper.into_base().scalar_fmadd(m, -n) >= T::ZERO);
                }
                let read = |j| {
                    path.samples()
                        .nth(j)
                        .unwrap()
                        .unwrap()
                        .sample
                        .fraction_killed
                        .into_base()
                };
                native[i] = read(to) - read(from);
                assert_eq!(single.change.min.into_base(), native[i]);
                assert_eq!(single.change.max.into_base(), native[i]);
                assert_eq!(single.change.min_id, IDS[i]);
                let tolerance = T::from_integer(64) * T::EPSILON;
                assert!((native[i] - exact).abs() <= tolerance);
                expected_min = expected_min.min(exact);
                expected_max = expected_max.max(exact);
            }
            let low = (0..3)
                .min_by(|&i, &j| native[i].partial_cmp(&native[j]).unwrap())
                .unwrap();
            let high = (0..3)
                .min_by(|&i, &j| native[j].partial_cmp(&native[i]).unwrap())
                .unwrap();
            assert_eq!(
                (result.change.min_id, result.change.max_id),
                (IDS[low], IDS[high])
            );
            assert_eq!(
                (result.change.min.into_base(), result.change.max.into_base()),
                (native[low], native[high])
            );
            let limit = T::from_integer(128) * T::EPSILON;
            assert!(
                expected_min - result.lower.into_base() <= limit
                    && result.upper.into_base() - expected_max <= limit
            );
        });
    });
}
proptest! {
    #![proptest_config(ProptestConfig{cases:256,rng_seed:proptest::test_runner::RngSeed::Fixed(0xEC50_0011),failure_persistence:None,..ProptestConfig::default()})]
    #[test]
    fn same_row_rational_differences(choices in prop::array::uniform3(prop::array::uniform2((0_i64..=4,0_i64..=1))),scale in -96_i32..=96,from in 0_usize..4,to in 0_usize..4){
        trace::traced(||{paired::<f32>(choices,scale,from,to);paired::<f64>(choices,scale,from,to);});
    }
}

fn boxes<T: RealField>() {
    let assay = fixture::assay();
    let one = T::ONE;
    let (fits, rows) = info_span!("arrange").in_scope(|| {
        let fits = ["A", "B"].map(|id| CellKillFit {
            agent: CellKillAgent::Reported(id),
            ..fixture::fit(&assay, one, one, one)
        });
        let rows = [[(0, 1), (1, 3)], [(1, 2), (0, 1)]].map(|axes| {
            core::array::from_fn::<_, 2, _>(|i| {
                let (a, b) = axes[i];
                CellKillExposure {
                    agent: fits[i].agent,
                    uncertainty: ConcentrationUncertainty::ConfidenceInterval {
                        lower: MolarConcentration::from_base(T::from_integer(a)),
                        upper: MolarConcentration::from_base(T::from_integer(b)),
                        level: one - one.scale_binary(-4),
                    },
                    ..fixture::exposure(T::ZERO, one)
                }
            })
        });
        (fits, rows)
    });
    let models = fits.each_ref().map(|f| DirectCellKill::new(f).unwrap());
    let pair = ExposurePair {
        source: "common experiment",
        evidence: EvidenceKind::Assumed,
        offsets: [T::ZERO, one].map(Time::from_base),
        marginals: rows.each_ref(),
    };
    let result = info_span!("act").in_scope(|| IntervalChange::predict(&models, &pair).unwrap());
    info_span!("assert").in_scope(|| {
        let lo = result.lower.into_base();
        let hi = result.upper.into_base();
        assert!(core::ptr::eq(result.pair, &pair));
        assert_eq!(
            result.coverage_lower_bound.unwrap().into_base(),
            T::from_f64(0.75)
        );
        // [1/2,7/8] to [1/2,5/6]
        assert!(lo <= -T::from_f64(0.375) && hi.scalar_fmadd(T::from_integer(3), -one) >= T::ZERO);
        let budget = T::from_integer(128) * T::EPSILON;
        assert!(-T::from_f64(0.375) - lo <= budget && hi - one / T::from_integer(3) <= budget);
        let mixed = [fixture::exposure(T::ZERO, one), rows[1][1]];
        let reported = ExposurePair {
            marginals: [&rows[0], &mixed],
            ..pair
        };
        assert!(
            IntervalChange::predict(&models, &reported)
                .unwrap()
                .coverage_lower_bound
                .is_none()
        );
        let loose = rows.map(|r| {
            r.map(|mut e| {
                if let ConcentrationUncertainty::ConfidenceInterval { ref mut level, .. } =
                    e.uncertainty
                {
                    *level = one.scale_binary(-1);
                }
                e
            })
        });
        let uninformative = ExposurePair {
            marginals: loose.each_ref(),
            ..pair
        };
        assert_eq!(
            IntervalChange::predict(&models, &uninformative)
                .unwrap()
                .coverage_lower_bound
                .unwrap()
                .into_base(),
            T::ZERO
        );
    });
}

#[test]
fn continuous_endpoints_and_joint_coverage() {
    trace::traced(|| {
        boxes::<f32>();
        boxes::<f64>();
    });
}

fn single_agent<T: RealField>() {
    use panacea_response::{CombinationError, IntervalChangeError, IntervalError};
    let one = T::ONE;
    let half = one.scale_binary(-1);
    let assay = fixture::assay();
    let fit = fixture::fit(&assay, one, one, one);
    let models = [DirectCellKill::new(&fit).unwrap()];
    let block = |c: T, level: T| {
        [CellKillExposure {
            uncertainty: ConcentrationUncertainty::ConfidenceInterval {
                lower: MolarConcentration::from_base(c),
                upper: MolarConcentration::from_base(c),
                level,
            },
            ..fixture::exposure(c, c)
        }]
    };
    let (start, end) = info_span!("arrange").in_scope(|| {
        (
            block(T::ZERO, half + T::EPSILON.scale_binary(-1)),
            block(one, half),
        )
    });
    let pair = ExposurePair {
        source: "adjacent levels",
        evidence: EvidenceKind::Assumed,
        offsets: [one, T::ZERO].map(Time::from_base),
        marginals: [&start, &end],
    };
    let response = info_span!("act").in_scope(|| IntervalChange::predict(&models, &pair).unwrap());
    info_span!("assert").in_scope(|| {
        assert_eq!(
            response.coverage_lower_bound.unwrap().into_base(),
            T::EPSILON.scale_binary(-1)
        );
        assert!(response.lower.into_base() <= half && response.upper.into_base() >= half);
        let reverse = ExposurePair {
            marginals: [&end, &start],
            offsets: [T::ZERO, one].map(Time::from_base),
            ..pair
        };
        let r = IntervalChange::predict(&models, &reverse).unwrap();
        assert_eq!(r.lower.into_base(), -response.upper.into_base());
        assert_eq!(r.upper.into_base(), -response.lower.into_base());
        let other = CellKillFit {
            agent: CellKillAgent::Reported("B"),
            ..fit
        };
        assert!(matches!(
            IntervalChange::predict(&[DirectCellKill::new(&other).unwrap()], &pair),
            Err(IntervalChangeError::AgentMismatch { agent: 0 })
        ));
        let mut steep = fit;
        steep.hill.value =
            aequitas::systems::si::quantities::Dimensionless::from_base(T::from_integer(2048));
        let fail = block(half, half);
        let bad = ExposurePair {
            marginals: [&start, &fail],
            ..pair
        };
        assert!(matches!(
            IntervalChange::predict(&[DirectCellKill::new(&steep).unwrap()], &bad),
            Err(IntervalChangeError::Endpoint {
                offset: 1,
                source: CombinationError::Endpoint {
                    agent: 0,
                    source: IntervalError::Lower(_),
                    ..
                }
            })
        ));
    });
}
#[test]
fn one_agent_reversed_offsets_and_adjacent_levels() {
    trace::traced(|| {
        single_agent::<f32>();
        single_agent::<f64>();
    });
}

#[cfg(feature = "stages")]
#[path = "paired_change/stages.rs"]
mod stages;
