#![cfg(feature = "pharmacodynamics")]

use aequitas::systems::si::quantities::MolarConcentration;
use panacea_core::{
    ConcentrationUncertainty::*,
    EstimateError, EvidenceKind,
    pd::{CellKillAgent, CellKillExposure, ExposureError},
};
use tracing::info_span;
#[path = "common/trace.rs"]
mod trace;

#[test]
fn explicit_bounds_preserve_confidence_and_reject_spreads() {
    trace::traced(|| {
        let (lower, upper, level) = info_span!("arrange").in_scope(|| {
            (
                MolarConcentration::from_base(-0.0_f64),
                MolarConcentration::from_base(0.002),
                0.95,
            )
        });
        let record = CellKillExposure {
            agent: CellKillAgent::Reported("A"),
            source: "synthetic assay",
            evidence: EvidenceKind::Assumed,
            uncertainty: ConfidenceInterval {
                lower,
                upper,
                level,
            },
        };
        let check = |uncertainty| {
            info_span!("act").in_scope(|| {
                CellKillExposure {
                    uncertainty,
                    ..record
                }
                .bounds()
            })
        };
        let valid = check(record.uncertainty);
        info_span!("assert").in_scope(|| {
            assert_eq!(valid, Ok([lower, upper]));
            assert_eq!(
                check(ReportedInterval {
                    lower,
                    upper: lower
                }),
                Ok([lower; 2])
            );
            assert_eq!(
                check(ReportedInterval {
                    lower: upper,
                    upper: lower
                }),
                Err(ExposureError::Invalid(EstimateError::Interval))
            );
            for value in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let x = MolarConcentration::from_base(value);
                for interval in [
                    ReportedInterval { lower: x, upper },
                    ReportedInterval { lower, upper: x },
                ] {
                    assert_eq!(
                        check(interval),
                        Err(ExposureError::Invalid(EstimateError::Interval))
                    );
                }
            }
            for invalid in [0.0, 1.0, level + 1.0, f64::NAN] {
                assert_eq!(
                    check(ConfidenceInterval {
                        lower,
                        upper,
                        level: invalid
                    }),
                    Err(ExposureError::Invalid(EstimateError::ConfidenceLevel))
                );
            }
            for spread in [StandardDeviation(upper), StandardError(upper)] {
                assert_eq!(check(spread), Err(ExposureError::MissingBounds));
            }
            assert_eq!(
                CellKillExposure {
                    source: " ",
                    ..record
                }
                .bounds(),
                Err(ExposureError::MissingSource)
            );
            assert_eq!(
                CellKillExposure {
                    agent: CellKillAgent::Reported(""),
                    ..record
                }
                .bounds(),
                Err(ExposureError::BlankAgent)
            );
        });
    });
}
