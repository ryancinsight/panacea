use aequitas::systems::si::quantities::MolarConcentration;
use eunomia::RealField;

use super::CellKillAgent;
use crate::{ConcentrationUncertainty, EstimateError, EvidenceKind, validation::has_text};

/// Exposure evidence for a single agent on the functional assay basis.
/// Keep a reported interval distinct from a confidence interval and its level.
#[derive(Clone, Copy, Debug)]
pub struct CellKillExposure<'source, T: RealField> {
    pub agent: CellKillAgent<'source>,
    pub source: &'source str,
    pub evidence: EvidenceKind,
    pub uncertainty: ConcentrationUncertainty<T>,
}

/// Reason an exposure cannot supply a closed concentration interval.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExposureError {
    MissingSource,
    BlankAgent,
    Invalid(EstimateError),
    /// A standard error or deviation does not specify bounds.
    MissingBounds,
}

impl<T: RealField> CellKillExposure<'_, T> {
    /// Validate the source, identity and uncertainty, including a reported level.
    ///
    /// # Errors
    /// Rejects missing provenance, invalid statistics, and spreads without
    /// explicit endpoints. Zero and equal concentrations are valid.
    #[inline]
    pub fn bounds(&self) -> Result<[MolarConcentration<T>; 2], ExposureError> {
        if !has_text(self.source) {
            return Err(ExposureError::MissingSource);
        }
        if !self.agent.has_identity() {
            return Err(ExposureError::BlankAgent);
        }
        self.uncertainty
            .validate()
            .map_err(ExposureError::Invalid)?;
        match self.uncertainty {
            ConcentrationUncertainty::ReportedInterval { lower, upper }
            | ConcentrationUncertainty::ConfidenceInterval { lower, upper, .. } => {
                Ok([lower, upper])
            }
            ConcentrationUncertainty::StandardDeviation(_)
            | ConcentrationUncertainty::StandardError(_) => Err(ExposureError::MissingBounds),
        }
    }
}
