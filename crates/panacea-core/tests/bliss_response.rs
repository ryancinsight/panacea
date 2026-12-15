#![cfg(feature = "pharmacodynamics")]

use aequitas::systems::si::{
    quantities::{Dimensionless, MolarConcentration},
    units::MicromolePerLiter,
};
use eunomia::{RealField, UnitScalar};
use panacea_core::{
    AssayConditions, AssayContext, AssayMethod, EvidenceKind,
    pd::{BlissError, CellKillAgent, CellKillAssay, CellKillObservation, CellKillPanel},
};
use proptest::prelude::*;
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

const SOURCE: &str = "https://doi.org/10.1016/j.trecan.2022.06.009";

fn assay<T: RealField>() -> CellKillAssay<'static, T> {
    CellKillAssay {
        context: AssayContext {
            method: Some(AssayMethod::FunctionalResponse),
            protocol: Some("Cell-kill independence examples and analytical qualification"),
            conditions: AssayConditions::default(),
        },
        specimen: "Conceptual cancer cell population",
        control_basis: "Untreated survival normalized to one",
        taxon: None,
        source: SOURCE,
    }
}

fn observation<T: RealField>(
    label: &'static str,
    fraction: T,
    exposure: Option<MolarConcentration<T>>,
) -> CellKillObservation<'static, T> {
    CellKillObservation {
        agent: CellKillAgent::Reported(label),
        concentration: exposure,
        fraction_killed: Dimensionless::from_base(fraction),
        evidence: EvidenceKind::Assumed,
        uncertainty: None,
    }
}

fn bounds<T: RealField>(actual: T, expected: T, epsilon_count: i64) {
    assert!(
        (actual - expected).abs() <= T::from_integer(epsilon_count) * T::EPSILON,
        "{actual:?} versus {expected:?}"
    );
}

fn replay_published_examples<T: RealField>() {
    // Pomeroy et al. explicitly give both equal-effect examples, at their
    // hypothetical monotherapy exposures. The source does not name the doses.
    for (single, expected) in [(0.9, 0.99), (0.5, 0.75)] {
        let (assay, observations) = info_span!("arrange").in_scope(|| {
            let single = T::from_f64(single);
            (
                assay(),
                [
                    observation("A", single, None),
                    observation("B", single, None),
                ],
            )
        });
        let panel = CellKillPanel {
            assay: &assay,
            monotherapies: &observations,
        };
        let output = info_span!("act").in_scope(|| panel.expected_kill().unwrap());
        info_span!("assert").in_scope(|| {
            bounds(output.into_base(), T::from_f64(expected), 4);
            assert_eq!(panel.assay.source, SOURCE);
            assert!(core::ptr::eq(panel.monotherapies, &observations));
        });
    }
}

#[test]
fn published_cell_kill_examples_match_in_both_native_precisions() {
    trace::traced(|| {
        replay_published_examples::<f32>();
        replay_published_examples::<f64>();
    });
}

fn replay_independent_software<T: RealField + UnitScalar>() {
    // The independent synergy 1.0.0 reference used saturating survival curves
    // with half response at 1 µmol/L. The records retain the corresponding
    // monotherapy kills as point predictions.
    let mut assay = assay::<T>();
    assay.source = "https://doi.org/10.1093/bioinformatics/btaa826";
    assay.specimen = "Synthetic matched response panel";
    assay.context.protocol = Some("synergy 1.0.0, Bliss reference evaluation");
    for (concentrations, single_kills, expected) in [
        ([0.25, 4.0], [0.2, 0.8], 0.84),
        ([4.0, 4.0], [0.8, 0.8], 0.96),
    ] {
        let monotherapies = info_span!("arrange").in_scope(|| {
            core::array::from_fn(|index| {
                let exposure = MolarConcentration::from_unit::<MicromolePerLiter>(T::from_f64(
                    concentrations[index],
                ));
                let mut record = observation(
                    ["A", "B"][index],
                    T::from_f64(single_kills[index]),
                    Some(exposure),
                );
                record.evidence = EvidenceKind::Predicted;
                record
            })
        });
        let panel: CellKillPanel<'_, '_, T, 2> = CellKillPanel {
            assay: &assay,
            monotherapies: &monotherapies,
        };
        let output = info_span!("act").in_scope(|| panel.expected_kill().unwrap().into_base());
        info_span!("assert").in_scope(|| bounds(output, T::from_f64(expected), 4));
    }
}

#[test]
fn matches_independently_computed_bliss_at_typed_exposures() {
    trace::traced(|| {
        replay_independent_software::<f32>();
        replay_independent_software::<f64>();
    });
}

fn verify_pair<'source>(
    assay: &CellKillAssay<'source, f64>,
    monotherapies: &[CellKillObservation<'source, f64>; 2],
) -> Result<Dimensionless<f64>, BlissError<'source, f64>> {
    CellKillPanel {
        assay,
        monotherapies,
    }
    .expected_kill()
}

#[test]
fn rejects_invalid_or_duplicate_records_before_evaluating() {
    trace::traced(|| {
        let (mut assay, mut observations) = info_span!("arrange").in_scope(|| {
            (
                assay::<f64>(),
                [observation("A", 1.0, None), observation("B", 0.625, None)],
            )
        });
        let mut rejected = Vec::new();
        {
            let span = info_span!("act");
            let _guard = span.enter();
            assay.control_basis = " ";
            rejected.push(verify_pair(&assay, &observations).unwrap_err());
            assay = self::assay();
            assay.context.method = Some(AssayMethod::RadioligandBinding);
            rejected.push(verify_pair(&assay, &observations).unwrap_err());
            assay = self::assay();
            observations[1].agent = observations[0].agent;
            rejected.push(verify_pair(&assay, &observations).unwrap_err());
            observations[1] = observation(
                "B",
                0.625,
                Some(MolarConcentration::from_base(f64::INFINITY)),
            );
            rejected.push(verify_pair(&assay, &observations).unwrap_err());
            observations[1] = observation("B", 0.625, Some(MolarConcentration::from_base(0.0)));
            rejected.push(verify_pair(&assay, &observations).unwrap_err());
            observations[1] = observation(" ", 0.625, None);
            rejected.push(verify_pair(&assay, &observations).unwrap_err());
            observations[1] = observation("B", 0.625, None);
            observations[1].uncertainty = Some(" ");
            rejected.push(verify_pair(&assay, &observations).unwrap_err());
        }
        info_span!("assert").in_scope(|| {
            assert_eq!(
                rejected,
                [
                    BlissError::MissingControlBasis,
                    BlissError::AssayMethod(Some(AssayMethod::RadioligandBinding)),
                    BlissError::DuplicateAgent {
                        first: 0,
                        repeated: 1
                    },
                    BlissError::Concentration { index: 1 },
                    BlissError::NonzeroControl { index: 1 },
                    BlissError::BlankAgent { index: 1 },
                    BlissError::BlankUncertainty { index: 1 },
                ]
            );
            assert!(matches!(
                verify_pair(&assay, &[observations[0], observation("B", f64::NAN, None)]),
                Err(BlissError::Fraction { index: 1, .. })
            ));
            assert_eq!(
                CellKillPanel {
                    assay: &assay,
                    monotherapies: &[]
                }
                .expected_kill(),
                Err(BlissError::TooFewAgents)
            );
            assert_eq!(
                CellKillPanel {
                    assay: &assay,
                    monotherapies: &[observations[0]]
                }
                .expected_kill(),
                Err(BlissError::TooFewAgents)
            );
        });
    });
}

fn evaluate<T: RealField + UnitScalar>(effects: [T; 3]) -> Result<T, BlissError<'static, T>> {
    let assay = assay();
    // Different nonzero monotherapy exposures keep the record role explicit.
    let records = [3, 7, 11].map(|micromolar| {
        MolarConcentration::from_unit::<MicromolePerLiter>(T::from_integer(micromolar))
    });
    let [first, second, third] = effects;
    let monotherapies = [
        observation("A", first, Some(records[0])),
        observation("B", second, Some(records[1])),
        observation("C", third, Some(records[2])),
    ];
    CellKillPanel {
        assay: &assay,
        monotherapies: &monotherapies,
    }
    .expected_kill()
    .map(Dimensionless::into_base)
}

fn edges<T: RealField + UnitScalar>(least: T) {
    let zero = T::ZERO;
    let one = T::ONE;
    let half = one / T::from_integer(2);
    // At h=1/2 the union with l=eps/2 lies halfway to the next
    // representable number. Probe both neighbors of l and the even tie.
    let step = T::EPSILON.scale_binary(-1);
    let below = step * (one - step);
    let above = step * (one + T::EPSILON);
    for (input, expected) in info_span!("arrange").in_scope(|| {
        [
            ([zero; 3], Ok(zero)),
            ([half, zero, zero], Ok(half)),
            ([half, below, zero], Ok(half)),
            ([half, step, zero], Ok(half)),
            ([above, zero, half], Ok(half + step)),
            // Two successive ties round down. Combining the two small
            // effects first instead advances the result by one ulp.
            ([half, step, step], Ok(half)),
            ([step, step, half], Ok(half + step)),
            ([half, one, least], Ok(one)),
            // For least subnormal q, 2q − q² rounds to 2q since q² < q/2.
            ([least, least, zero], Ok(least + least)),
            ([T::EPSILON, zero, zero], Ok(T::EPSILON)),
            ([one, one, one], Ok(one)),
        ]
    }) {
        let actual = info_span!("act").in_scope(|| evaluate(input));
        info_span!("assert").in_scope(|| assert_eq!(actual, expected));
    }
}

#[test]
fn provider_boundaries_and_resolution_are_explicit() {
    trace::traced(|| {
        edges(f32::from_bits(1));
        edges(f64::from_bits(1));
    });
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 128,
        rng_seed: proptest::test_runner::RngSeed::Fixed(1939),
        failure_persistence: None,
        ..ProptestConfig::default()
    })]
    #[test]
    fn three_agent_response_matches_exact_joint_event_counts(a in 0_u32..257, b in 0_u32..257, c in 0_u32..257) {
        trace::traced(|| {
            let input = [a, b, c];
            let numerator = info_span!("arrange").in_scope(|| {
                // Enumerate seven disjoint event combinations as whole counts
                // over the Cartesian product of 256 equiprobable labels per intervention.
                (1..8).map(|mask| {
                    input.into_iter().enumerate().map(|(index, killed)| {
                        if mask & (1 << index) == 0 { 256 - killed } else { killed }
                    }).product::<u32>()
                }).sum::<u32>()
            });
            let output = info_span!("act").in_scope(|| [
                f64::from(evaluate(input.map(|count| count as f32 / 256.0)).unwrap()),
                evaluate(input.map(|count| f64::from(count) / 256.0)).unwrap(),
            ]);
            info_span!("assert").in_scope(|| {
                // Numerator and denominator have at most 24 significant bits.
                let reference = f64::from(numerator) / 16_777_216.0;
                assert_eq!(output, [reference; 2]);
            });
        });
    }
}
