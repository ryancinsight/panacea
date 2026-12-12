use aequitas::systems::si::quantities::{Dimensionless, MolarConcentration};
use eunomia::RealField;

use crate::{
    AssayContext, AssayError, AssayMethod, CompoundId, EvidenceKind, TaxonId, validation::has_text,
};

/// Shared specimen, control basis, assay and source for a cell-kill panel.
#[derive(Clone, Copy, Debug)]
pub struct CellKillAssay<'source, T: RealField> {
    /// Functional assay protocol and conditions.
    pub context: AssayContext<'source, T>,
    /// Source identifier or description of the biological specimen.
    pub specimen: &'source str,
    /// Untreated or vehicle control basis used to normalize the fractions.
    pub control_basis: &'source str,
    pub taxon: Option<TaxonId>,
    pub source: &'source str,
}

/// Intervention identity in the registry or the shared assay source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellKillAgent<'source> {
    Compound(CompoundId<'source>),
    /// Source-scoped treatment label for a reported or blinded intervention.
    Reported(&'source str),
}

/// One treatment-attributable cell-kill observation on the shared assay basis.
#[derive(Clone, Copy, Debug)]
pub struct CellKillObservation<'source, T: RealField> {
    pub agent: CellKillAgent<'source>,
    /// Molar concentration at which the single-agent effect was obtained, if reported.
    pub concentration: Option<MolarConcentration<T>>,
    /// Fraction of cells killed by treatment relative to the shared control basis.
    pub fraction_killed: Dimensionless<T>,
    /// Source-reported uncertainty, including the statistic and scale when available.
    pub uncertainty: Option<&'source str>,
    pub evidence: EvidenceKind,
}

/// A borrowed, matched panel of single-agent effects for an independence reference.
#[derive(Clone, Copy, Debug)]
pub struct CellKillPanel<'record, 'source, T: RealField, const N: usize> {
    pub assay: &'record CellKillAssay<'source, T>,
    pub monotherapies: &'record [CellKillObservation<'source, T>; N],
}

/// Invalid shared assay provenance for a response fit or matched panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellKillAssayError<'source> {
    MissingSource,
    MissingSpecimen,
    MissingControlBasis,
    InvalidAssay(AssayError),
    AssayMethod(Option<AssayMethod<'source>>),
}

impl<'source, T: RealField> CellKillAssay<'source, T> {
    pub(super) fn validate(&self) -> Result<(), CellKillAssayError<'source>> {
        if !has_text(self.source) {
            return Err(CellKillAssayError::MissingSource);
        }
        if !has_text(self.specimen) {
            return Err(CellKillAssayError::MissingSpecimen);
        }
        if !has_text(self.control_basis) {
            return Err(CellKillAssayError::MissingControlBasis);
        }
        self.context
            .validate()
            .map_err(CellKillAssayError::InvalidAssay)?;
        let method = self.context.method;
        if method != Some(AssayMethod::FunctionalResponse) {
            return Err(CellKillAssayError::AssayMethod(method));
        }

        Ok(())
    }
}

impl CellKillAgent<'_> {
    /// Registry identifiers can link sources. Reported labels are local
    /// to their source. The caller validates the records before matching.
    #[inline]
    #[must_use]
    pub fn matches(self, source: &str, other: CellKillAgent<'_>, other_source: &str) -> bool {
        self == other && (!matches!(self, Self::Reported(_)) || source == other_source)
    }

    pub(super) fn has_identity(self) -> bool {
        match self {
            Self::Reported(label) => has_text(label),
            Self::Compound(_) => true,
        }
    }
}
