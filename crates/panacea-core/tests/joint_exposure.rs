#![cfg(feature = "pharmacodynamics")]

use aequitas::systems::si::quantities::MolarConcentration;
use panacea_core::{
    ConcentrationUncertainty, EvidenceKind,
    pd::{
        CellKillAgent, CellKillExposure, ExposureDomain, ExposureError, ExposureRegion,
        JointExposure, JointExposureError as Error,
    },
};
use tracing::info_span;
#[path = "common/trace.rs"]
mod trace;

fn exposure(name: &'static str) -> CellKillExposure<'static, f64> {
    CellKillExposure {
        agent: CellKillAgent::Reported(name),
        source: "paired study",
        evidence: EvidenceKind::Measured,
        uncertainty: ConcentrationUncertainty::ConfidenceInterval {
            lower: MolarConcentration::from_base(0.0),
            upper: MolarConcentration::from_base(2.0),
            level: 0.95,
        },
    }
}

#[test]
fn every_region_must_be_a_nonempty_subset_of_the_declared_marginals() {
    trace::traced(|| {
        let marginals = info_span!("arrange").in_scope(|| ["A", "B"].map(exposure));
        let joint = JointExposure {
            marginals: &marginals,
            source: "paired observations",
            evidence: EvidenceKind::Derived,
            domain: ExposureDomain::Cartesian,
        };
        let check = |bounds: [f64; 2]| {
            let m = MolarConcentration::from_base;
            let first = ExposureRegion {
                bounds: [[m(0.0), m(2.0)]; 2],
            };
            let second = ExposureRegion {
                bounds: [[m(0.0), m(0.0)], bounds.map(m)],
            };
            info_span!("act").in_scope(|| {
                JointExposure {
                    domain: ExposureDomain::Regions(&[first, second]),
                    ..joint
                }
                .validate()
            })
        };
        info_span!("assert").in_scope(|| {
            assert_eq!(joint.validate(), Ok(()));
            assert_eq!(check([-0.0, 2.0]), Ok(()));
            assert_eq!(check([2.0, 2.0]), Ok(()));
            for bounds in [
                [0.0, 2.0_f64.next_up()],
                [0.0_f64.next_down(), 0.0],
                [1.0, 0.5],
                [0.0, f64::INFINITY],
                [f64::NAN, 1.0],
                [1.0, f64::NAN],
            ] {
                assert_eq!(
                    check(bounds),
                    Err(Error::InvalidRegion {
                        region: 1,
                        agent: 1
                    })
                );
            }
            assert_eq!(
                JointExposure {
                    domain: ExposureDomain::Regions(&[]),
                    ..joint
                }
                .validate(),
                Err(Error::EmptyDomain)
            );
            assert_eq!(
                JointExposure {
                    source: " ",
                    ..joint
                }
                .validate(),
                Err(Error::MissingSource)
            );
            assert_eq!(
                JointExposure {
                    marginals: &[marginals[0]; 2],
                    ..joint
                }
                .validate(),
                Err(Error::DuplicateAgent {
                    first: 0,
                    repeated: 1
                })
            );
            let spread = CellKillExposure {
                uncertainty: ConcentrationUncertainty::StandardError(
                    MolarConcentration::from_base(0.25),
                ),
                ..marginals[1]
            };
            assert_eq!(
                JointExposure {
                    marginals: &[marginals[0], spread],
                    ..joint
                }
                .validate(),
                Err(Error::Marginal {
                    agent: 1,
                    source: ExposureError::MissingBounds
                })
            );
            assert_eq!(
                JointExposure {
                    marginals: &[marginals[0]],
                    domain: ExposureDomain::Cartesian,
                    source: joint.source,
                    evidence: joint.evidence
                }
                .validate(),
                Err(Error::TooFewAgents)
            );
        });
    });
}
