use aequitas::systems::si::quantities::{Dimensionless, MolarConcentration};
use eunomia::RealField;

use super::{CellKillAgent, CellKillAssay, CellKillAssayError};
use crate::{
    ConcentrationEstimate, EstimateError, EvidenceKind,
    validation::{finite_positive, has_text},
};

/// A dimensionless fit parameter on the shared assay basis.
#[derive(Clone, Copy, Debug)]
pub struct FitParameter<'source, T: RealField> {
    pub value: Dimensionless<T>,
    /// Statistic and scale exactly as reported, when supplied.
    pub uncertainty: Option<&'source str>,
    pub evidence: EvidenceKind,
}

/// Zero-baseline Hill fit for the fraction killed relative to a named control.
///
/// EC50 is the concentration at half this fit's maximum attributable
/// effect. A binding affinity or an inhibition threshold cannot substitute.
#[derive(Clone, Copy, Debug)]
pub struct CellKillFit<'record, 'source, T: RealField> {
    pub assay: &'record CellKillAssay<'source, T>,
    pub agent: CellKillAgent<'source>,
    pub ec50: ConcentrationEstimate<T>,
    pub ec50_evidence: EvidenceKind,
    pub hill: FitParameter<'source, T>,
    pub maximum: FitParameter<'source, T>,
}

/// Failure qualifying the evidence for a direct response.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FitError<'source> {
    Assay(CellKillAssayError<'source>),
    BlankAgent,
    Estimate(EstimateError),
    Censored,
    Hill,
    Maximum,
    BlankUncertainty,
}

impl<'source, T: RealField> CellKillFit<'_, 'source, T> {
    /// Qualify the complete functional fit and return its point midpoint.
    ///
    /// # Errors
    /// Fails on invalid assay or agent, invalid or censored EC50, a nonpositive
    /// or nonfinite slope, a maximum outside (0,1], or blank uncertainty.
    #[inline]
    pub fn point_ec50(&self) -> Result<MolarConcentration<T>, FitError<'source>> {
        self.assay.validate().map_err(FitError::Assay)?;
        if !self.agent.has_identity() {
            return Err(FitError::BlankAgent);
        }
        self.ec50.validate().map_err(FitError::Estimate)?;
        let ConcentrationEstimate::Point { estimate, .. } = self.ec50 else {
            return Err(FitError::Censored);
        };
        if !finite_positive(self.hill.value.into_base()) {
            return Err(FitError::Hill);
        }
        let maximum = self.maximum.value.into_base();
        if !finite_positive(maximum) || maximum > T::ONE {
            return Err(FitError::Maximum);
        }
        if [self.hill.uncertainty, self.maximum.uncertainty]
            .into_iter()
            .flatten()
            .any(|s| !has_text(s))
        {
            return Err(FitError::BlankUncertainty);
        }
        Ok(estimate)
    }
}
