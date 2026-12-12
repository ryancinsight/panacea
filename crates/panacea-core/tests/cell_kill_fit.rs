#![cfg(feature = "pharmacodynamics")]

use aequitas::systems::si::quantities::{Dimensionless, MolarConcentration};
use panacea_core::{
    AssayConditions, AssayContext, AssayMethod, ConcentrationEstimate, ConcentrationUncertainty,
    EstimateError, EvidenceKind, LimitRelation,
    pd::{CellKillAgent, CellKillAssay, CellKillFit, FitError, FitParameter},
};
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

#[test]
fn functional_fit_requires_a_point_and_bounded_effect_evidence() {
    trace::traced(|| {
        let assay = info_span!("arrange").in_scope(|| CellKillAssay {
            context: AssayContext {
                method: Some(AssayMethod::FunctionalResponse),
                protocol: Some("Hill reference"),
                conditions: AssayConditions::default(),
            },
            specimen: "Synthetic population",
            control_basis: "Untreated survival = 1",
            taxon: None,
            source: "synergy 1.0.0",
        });
        let c = MolarConcentration::from_base(0.002_f64);
        let fit = CellKillFit {
            assay: &assay,
            agent: CellKillAgent::Reported("A"),
            ec50: ConcentrationEstimate::Point {
                estimate: c,
                uncertainty: Some(ConcentrationUncertainty::StandardError(
                    MolarConcentration::from_base(0.0001),
                )),
            },
            ec50_evidence: EvidenceKind::Derived,
            hill: FitParameter {
                value: Dimensionless::from_base(1.5),
                uncertainty: Some("SE 0.05"),
                evidence: EvidenceKind::Derived,
            },
            maximum: FitParameter {
                value: Dimensionless::from_base(0.875),
                uncertainty: None,
                evidence: EvidenceKind::Assumed,
            },
        };
        let binding = CellKillAssay {
            context: AssayContext {
                method: Some(AssayMethod::RadioligandBinding),
                ..assay.context
            },
            ..assay
        };
        let invalid = info_span!("act").in_scope(|| {
            [
                CellKillFit {
                    assay: &binding,
                    ..fit
                }
                .point_ec50(),
                CellKillFit {
                    agent: CellKillAgent::Reported(" "),
                    ..fit
                }
                .point_ec50(),
                CellKillFit {
                    ec50: ConcentrationEstimate::Limit {
                        threshold: c,
                        relation: LimitRelation::LessThan,
                    },
                    ..fit
                }
                .point_ec50(),
                CellKillFit {
                    ec50: ConcentrationEstimate::Point {
                        estimate: c,
                        uncertainty: Some(ConcentrationUncertainty::StandardError(
                            MolarConcentration::from_base(-1.0),
                        )),
                    },
                    ..fit
                }
                .point_ec50(),
                CellKillFit {
                    hill: FitParameter {
                        value: Dimensionless::from_base(f64::NAN),
                        ..fit.hill
                    },
                    ..fit
                }
                .point_ec50(),
                CellKillFit {
                    maximum: FitParameter {
                        value: Dimensionless::from_base(1.0_f64.next_up()),
                        ..fit.maximum
                    },
                    ..fit
                }
                .point_ec50(),
                CellKillFit {
                    maximum: FitParameter {
                        uncertainty: Some(" "),
                        ..fit.maximum
                    },
                    ..fit
                }
                .point_ec50(),
            ]
        });
        info_span!("assert").in_scope(|| {
            assert_eq!(fit.point_ec50(), Ok(c));
            assert!(matches!(invalid[0], Err(FitError::Assay(_))));
            assert_eq!(
                invalid[1..],
                [
                    Err(FitError::BlankAgent),
                    Err(FitError::Censored),
                    Err(FitError::Estimate(EstimateError::Spread)),
                    Err(FitError::Hill),
                    Err(FitError::Maximum),
                    Err(FitError::BlankUncertainty)
                ]
            );
        });
    });
}
