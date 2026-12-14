//! Disjoint outcome counts and constrained Bliss response through the public API.
use aequitas::systems::si::quantities::MolarConcentration;
use asclepius::{ResponseError, ValueKind};
use eunomia::RealField;
use panacea_core::{
    EvidenceKind,
    pd::{
        CellKillAgent, CellKillExposure, CellKillFit, ExposureDomain, ExposureRegion,
        JointExposure, JointExposureError,
    },
};
use panacea_response::{BlissInterval, CombinationError, DirectCellKill, IntervalError};
use proptest::prelude::*;
use tracing::info_span;
#[path = "common/interval.rs"]
mod fixture;
#[path = "../../panacea-core/tests/common/trace.rs"]
mod trace;
use fixture::{assay, exposure, fit};

fn region<T: RealField, const N: usize>(axes: [[T; 2]; N]) -> ExposureRegion<T, N> {
    ExposureRegion {
        bounds: axes.map(|a| a.map(MolarConcentration::from_base)),
    }
}

fn joint<'a, T: RealField, const N: usize>(
    marginals: &'a [CellKillExposure<'static, T>; N],
) -> JointExposure<'a, 'static, T, N> {
    JointExposure {
        marginals,
        source: "Declared joint exposure design",
        evidence: EvidenceKind::Assumed,
        domain: ExposureDomain::Cartesian,
    }
}

fn separated<T: RealField>() {
    let assay = assay();
    let one = T::ONE;
    let zero = T::ZERO;
    let [two, three, four] = [2, 3, 4].map(T::from_integer);
    let (fits, marginals, regions) = info_span!("arrange").in_scope(|| {
        let agents = ["A", "B"].map(CellKillAgent::Reported);
        (
            agents.map(|agent| CellKillFit {
                agent,
                ..fit(&assay, one, one, one)
            }),
            agents.map(|agent| CellKillExposure {
                agent,
                ..exposure(zero, four)
            }),
            [
                region([[zero, one], [three, four]]),
                region([[two, three], [zero, one]]),
            ],
        )
    });
    let models = fits.each_ref().map(|f| DirectCellKill::new(f).unwrap());
    let product = joint(&marginals);
    let matched = JointExposure {
        domain: ExposureDomain::Regions(&regions),
        ..product
    };
    let (full, restricted) = info_span!("act").in_scope(|| {
        (
            BlissInterval::predict(&models, &product).unwrap(),
            BlissInterval::predict(&models, &matched).unwrap(),
        )
    });
    info_span!("assert").in_scope(|| {
        assert!(core::ptr::eq(restricted.exposure, &matched));
        assert!(core::ptr::eq(restricted.models, &models));
        assert_eq!(full.lower.into_base(), zero);
        assert!(
            full.upper
                .into_base()
                .scalar_fmadd(T::from_integer(25), -T::from_integer(24))
                >= zero
        );
        assert_eq!([restricted.lower_region, restricted.upper_region], [1, 0]);
        assert!(restricted.lower.into_base().scalar_fmadd(three, -two) <= zero);
        assert!(
            restricted
                .upper
                .into_base()
                .scalar_fmadd(T::from_integer(10), -T::from_integer(9))
                >= zero
        );
        let [low, high] = restricted.corner_extrema.map(|p| p.into_base());
        let accuracy = T::from_integer(16) * T::EPSILON;
        assert!(
            (low - two / three).abs() <= accuracy && (high - T::from_f64(0.9)).abs() <= accuracy
        );
        assert!(
            restricted.lower.into_base() > one.scale_binary(-1)
                && restricted.upper.into_base() < T::from_f64(0.95)
        );
    });
}

#[test]
fn excluded_corners_cannot_determine_the_response() {
    trace::traced(|| {
        separated::<f32>();
        separated::<f64>();
    });
}

// For c=a², midpoint b², slope j/2, ceiling r/s, kill and
// survival counts are integers. Enumerate the seven nonempty
// disjoint kill patterns, independent of the provider recurrence.
fn counts([a, b, c]: [i64; 3]) -> (i64, i64) {
    let killed = [a, 3 * b * b, c.pow(3)];
    let total = [a + 1, 4 * (b * b + 4), 2 * (c.pow(3) + 27)];
    let n = (1..8)
        .map(|mask| {
            (0..3)
                .map(|i| {
                    if mask & (1 << i) == 0 {
                        total[i] - killed[i]
                    } else {
                        killed[i]
                    }
                })
                .product::<i64>()
        })
        .sum();
    (n, total.into_iter().product())
}

fn grid<T: RealField>(boxes: [[[i64; 2]; 3]; 2], shift: i32) {
    let concentration = |a: i64| T::from_integer(a * a).scale_binary(shift);
    let assay = assay();
    let (fits, marginals, regions) = info_span!(
        "arrange",
        ?boxes,
        shift,
        scalar = core::any::type_name::<T>()
    )
    .in_scope(|| {
        let agents = ["A", "B", "C"].map(CellKillAgent::Reported);
        let fits = core::array::from_fn::<_, 3, _>(|i| {
            let j = [1, 2, 3][i];
            CellKillFit {
                agent: agents[i],
                ..fit(
                    &assay,
                    concentration(j),
                    T::from_integer(j).scale_binary(-1),
                    T::from_f64([1.0, 0.75, 0.5][i]),
                )
            }
        });
        let marginals = agents.map(|agent| CellKillExposure {
            agent,
            ..exposure(T::ZERO, concentration(4))
        });
        let regions = boxes.map(|axes| region(axes.map(|a| a.map(concentration))));
        (fits, marginals, regions)
    });
    let models = fits.each_ref().map(|f| DirectCellKill::new(f).unwrap());
    let constraints = JointExposure {
        domain: ExposureDomain::Regions(&regions),
        ..joint(&marginals)
    };
    let result =
        info_span!("act").in_scope(|| BlissInterval::predict(&models, &constraints).unwrap());
    info_span!("assert").in_scope(|| {
        let lo = result.lower.into_base();
        let hi = result.upper.into_base();
        let mut min = T::ONE;
        let mut max = T::ZERO;
        assert!(lo >= T::ZERO && lo <= hi && hi <= T::ONE);
        for [x, y, z] in boxes {
            for a in x[0]..=x[1] {
                for b in y[0]..=y[1] {
                    for c in z[0]..=z[1] {
                        let (n, d) = counts([a, b, c]);
                        let (n, d) = (T::from_integer(n), T::from_integer(d));
                        assert!(lo.scalar_fmadd(d, -n) <= T::ZERO);
                        assert!(hi.scalar_fmadd(d, -n) >= T::ZERO);
                        min = min.min(n / d);
                        max = max.max(n / d);
                    }
                }
            }
        }
        let budget = T::from_integer(112) * T::EPSILON;
        assert!(min - lo <= budget && hi - max <= budget);
        let [first, last] = result.corner_extrema.map(|p| p.into_base());
        assert!(lo <= first && first <= last && last <= hi);
        assert!((first - min).abs() <= budget && (last - max).abs() <= budget);
    });
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        rng_seed: proptest::test_runner::RngSeed::Fixed(0xEC50_0008),
        failure_persistence: None,
        ..ProptestConfig::default()
    })]
    #[test]
    fn every_feasible_grid_point_is_enclosed(
        inputs in prop::array::uniform2(prop::array::uniform3(prop::array::uniform2(0_i64..=4))),
        shift in -149_i32..=123,
    ) {
        trace::traced(|| {
            let boxes = inputs.map(|axes| axes.map(|[a,b]| [a.min(b),a.max(b)]));
            grid::<f32>(boxes, shift);
            grid::<f64>(boxes, shift);
        });
    }
}

fn failures<T: RealField>(least: T) {
    let assay = assay();
    let other = panacea_core::pd::CellKillAssay {
        control_basis: "different control",
        ..assay
    };
    let one = T::ONE;
    let zero = T::ZERO;
    let (fits, marginals) = info_span!("arrange").in_scope(|| {
        let agents = ["A", "B"].map(CellKillAgent::Reported);
        (
            agents.map(|agent| CellKillFit {
                agent,
                ..fit(&assay, one, one + one, one)
            }),
            agents.map(|agent| CellKillExposure {
                agent,
                ..exposure(least, one)
            }),
        )
    });
    let models = fits.each_ref().map(|f| DirectCellKill::new(f).unwrap());
    let product = joint(&marginals);
    let safe = region([[one, one]; 2]);
    let allowed = [safe, safe];
    let restricted = JointExposure {
        domain: ExposureDomain::Regions(&allowed),
        ..product
    };
    let band = info_span!("act").in_scope(|| BlissInterval::predict(&models, &restricted).unwrap());
    let mixed = CellKillFit {
        assay: &other,
        ..fits[1]
    };
    info_span!("assert").in_scope(|| {
        assert_eq!(band.lower_region, 0);
        assert_eq!(band.upper_region, 0);
        assert_eq!(
            band.corner_extrema.map(|p| p.into_base()),
            [T::from_f64(0.75); 2]
        );
        assert_eq!(
            BlissInterval::predict(&models, &product).unwrap_err(),
            CombinationError::Endpoint {
                region: 0,
                agent: 0,
                source: IntervalError::Lower(ResponseError::UnresolvedPositive {
                    kind: ValueKind::Probability,
                })
            }
        );
        assert_eq!(
            BlissInterval::predict(&[models[1], models[0]], &restricted).unwrap_err(),
            CombinationError::AgentMismatch { agent: 0 }
        );
        assert_eq!(
            BlissInterval::predict(
                &[models[0], DirectCellKill::new(&mixed).unwrap()],
                &restricted
            )
            .unwrap_err(),
            CombinationError::AssayMismatch { agent: 1 }
        );
        let unlinked = [
            marginals[0],
            CellKillExposure {
                source: "unrelated source with the same label",
                ..marginals[1]
            },
        ];
        assert_eq!(
            BlissInterval::predict(
                &models,
                &JointExposure {
                    marginals: &unlinked,
                    ..restricted
                }
            )
            .unwrap_err(),
            CombinationError::AgentMismatch { agent: 1 }
        );
        let invalid = region([[one, one], [zero, one]]);
        let restricted = JointExposure {
            domain: ExposureDomain::Regions(&[safe, invalid]),
            ..product
        };
        assert_eq!(
            BlissInterval::predict(&models, &restricted).unwrap_err(),
            CombinationError::Domain(JointExposureError::InvalidRegion {
                region: 1,
                agent: 1
            })
        );
        let unresolved = region([[one, one], [least, one]]);
        let restricted = JointExposure {
            domain: ExposureDomain::Regions(&[safe, unresolved]),
            ..product
        };
        assert_eq!(
            BlissInterval::predict(&models, &restricted).unwrap_err(),
            CombinationError::Endpoint {
                region: 1,
                agent: 1,
                source: IntervalError::Lower(ResponseError::UnresolvedPositive {
                    kind: ValueKind::Probability,
                })
            }
        );
    });
}

#[test]
fn only_feasible_endpoints_are_evaluated_and_errors_are_indexed() {
    trace::traced(|| {
        failures(f32::from_bits(1));
        failures(f64::from_bits(1));
    });
}

fn small<T: RealField>() {
    let assay = assay();
    let p = T::EPSILON * T::EPSILON;
    let agents = ["A", "B"].map(CellKillAgent::Reported);
    let fits = info_span!("arrange").in_scope(|| {
        agents.map(|agent| CellKillFit {
            agent,
            ..fit(&assay, T::ONE, T::ONE, p + p)
        })
    });
    let models = fits.each_ref().map(|f| DirectCellKill::new(f).unwrap());
    for value in [T::ZERO, T::ONE] {
        let marginals = agents.map(|agent| CellKillExposure {
            agent,
            ..exposure(value, value)
        });
        let domain = joint(&marginals);
        let result =
            info_span!("act").in_scope(|| BlissInterval::predict(&models, &domain).unwrap());
        info_span!("assert").in_scope(|| {
            if value == T::ZERO {
                assert_eq!(
                    (result.lower.into_base(), result.upper.into_base()),
                    (T::ZERO, T::ZERO)
                );
            } else {
                // Exact value 2p-p² is just below 2p.
                assert_eq!(result.corner_extrema.map(|x| x.into_base()), [p + p; 2]);
                assert!(result.lower.into_base() > p && result.lower.into_base() < p + p);
                assert!(
                    result.upper.into_base() >= p + p
                        && result.upper.into_base() < T::from_integer(3) * p
                );
            }
        });
    }
}
#[test]
fn controls_are_exact_and_tiny_joint_effects_remain_resolved() {
    trace::traced(|| {
        small::<f32>();
        small::<f64>();
    });
}

fn ties<T: RealField>() {
    let assay = assay();
    let half = T::ONE.scale_binary(-1);
    let step = T::EPSILON.scale_binary(-1);
    let agents = ["A", "B"].map(CellKillAgent::Reported);
    let marginals = agents.map(|agent| CellKillExposure {
        agent,
        ..exposure(T::ONE, T::ONE)
    });
    let domain = joint(&marginals);
    // Union of 1/2 with j * step is 1/2 + j * step/2.
    // Odd j places the exact result between adjacent floats.
    for (j, below, even) in [(1, half, half), (3, half + step, half + T::EPSILON)] {
        let fits = info_span!("arrange", j).in_scope(|| {
            [
                fit(&assay, T::ONE, T::ONE, T::ONE),
                CellKillFit {
                    agent: agents[1],
                    ..fit(&assay, T::ONE, T::ONE, T::from_integer(j) * T::EPSILON)
                },
            ]
        });
        let models = fits.each_ref().map(|f| DirectCellKill::new(f).unwrap());
        let result =
            info_span!("act").in_scope(|| BlissInterval::predict(&models, &domain).unwrap());
        info_span!("assert").in_scope(|| {
            assert_eq!(result.corner_extrema.map(|v| v.into_base()), [even; 2]);
            assert!(result.lower.into_base() <= below);
            assert!(result.upper.into_base() >= below + step);
        });
    }
}

#[test]
fn union_encloses_both_directions_of_halfway_rounding() {
    trace::traced(|| {
        ties::<f32>();
        ties::<f64>();
    });
}
