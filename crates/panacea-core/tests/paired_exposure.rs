#![cfg(feature = "pharmacodynamics")]
use aequitas::systems::si::quantities::{MolarConcentration, Time};
use panacea_core::{
    ConcentrationUncertainty, EvidenceKind,
    pd::{CellKillAgent, CellKillExposure, ExposurePair, PairError},
};
use tracing::info_span;
#[path = "common/trace.rs"]
mod trace;

#[test]
fn calibration_metadata_does_not_override_pair_validation() {
    trace::traced(|| {
        let rows = info_span!("arrange").in_scope(|| {
            ["A", "B"].map(|id| CellKillExposure {
                agent: CellKillAgent::Reported(id),
                source: "assay",
                evidence: EvidenceKind::Measured,
                uncertainty: ConcentrationUncertainty::ConfidenceInterval {
                    lower: MolarConcentration::from_base(0.),
                    upper: MolarConcentration::from_base(1.),
                    level: 0.95_f64,
                },
            })
        });
        let pair = ExposurePair {
            offsets: [0., 1.].map(Time::from_base),
            marginals: [&rows, &rows],
            source: "paired samples",
            evidence: EvidenceKind::Derived,
        };
        let result = info_span!("act").in_scope(|| pair.validate());
        info_span!("assert").in_scope(|| {
            assert_eq!(result, Ok(()));
            for t in [0., -1., f64::INFINITY, f64::NAN] {
                assert_eq!(
                    ExposurePair {
                        offsets: [0., t].map(Time::from_base),
                        ..pair
                    }
                    .validate(),
                    Err(PairError::Offsets)
                );
            }
            assert_eq!(
                ExposurePair {
                    source: " ",
                    ..pair
                }
                .validate(),
                Err(PairError::MissingSource)
            );
            assert_eq!(
                ExposurePair {
                    marginals: [&rows, &[rows[1], rows[0]]],
                    ..pair
                }
                .validate(),
                Err(PairError::AgentMismatch { agent: 0 })
            );
            let different = CellKillExposure {
                source: "unlinked",
                ..rows[1]
            };
            assert_eq!(
                ExposurePair {
                    marginals: [&rows, &[rows[0], different]],
                    ..pair
                }
                .validate(),
                Err(PairError::AgentMismatch { agent: 1 })
            );
            assert_eq!(
                ExposurePair {
                    marginals: [&[rows[0]; 2]; 2],
                    ..pair
                }
                .validate(),
                Err(PairError::DuplicateAgent {
                    first: 0,
                    repeated: 1
                })
            );
            let invalid = CellKillExposure {
                uncertainty: ConcentrationUncertainty::StandardError(
                    MolarConcentration::from_base(0.5),
                ),
                ..rows[1]
            };
            assert!(matches!(
                ExposurePair {
                    marginals: [&rows, &[rows[0], invalid]],
                    ..pair
                }
                .validate(),
                Err(PairError::Marginal {
                    offset: 1,
                    agent: 1,
                    ..
                })
            ));
            assert_eq!(
                ExposurePair {
                    marginals: [&[]; 2],
                    offsets: pair.offsets,
                    source: pair.source,
                    evidence: pair.evidence
                }
                .validate(),
                Err(PairError::NoAgents)
            );
        });
    });
}
