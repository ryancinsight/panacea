use aequitas::{
    Quantity,
    dimension::DivideDimension,
    systems::si::{dimensions, quantities::Frequency},
};
use eunomia::RealField;

use crate::{Affinity, AssayContext, EvidenceKind};

/// Change in molar concentration per unit time, in mol/(m³·s).
pub type MolarConcentrationRate<T> =
    Quantity<T, <dimensions::MolarConcentration as DivideDimension<dimensions::Time>>::Output>;

/// Source-reported uncertainty of the turnover number on its stated enzyme basis.
#[derive(Clone, Copy, Debug)]
pub enum TurnoverUncertainty<T: RealField> {
    StandardDeviation(Frequency<T>),
    StandardError(Frequency<T>),
    /// Symmetric spread with an unspecified statistic.
    ReportedSpread(Frequency<T>),
}

impl<T: RealField> TurnoverUncertainty<T> {
    pub(super) fn magnitude(self) -> T {
        match self {
            Self::StandardDeviation(value)
            | Self::StandardError(value)
            | Self::ReportedSpread(value) => value.into_base(),
        }
    }
}

/// Maximum turnovers per unit time on an explicitly reported enzyme basis.
#[derive(Clone, Copy, Debug)]
pub struct TurnoverNumber<'source, T: RealField> {
    pub estimate: Frequency<T>,
    pub uncertainty: Option<TurnoverUncertainty<T>>,
    /// The definition of enzyme concentration used to normalize this result.
    pub enzyme_basis: &'source str,
    pub evidence: EvidenceKind,
}

/// Parameters for one uninhibited, single-substrate initial-rate fit.
#[derive(Clone, Copy, Debug)]
pub struct TurnoverFit<'record, 'source, T: RealField, A = AssayContext<'source, T>> {
    /// The Michaelis constant and the source, target, substrate and assay for both estimates.
    pub michaelis_constant: &'record Affinity<'source, T, A>,
    pub turnover: TurnoverNumber<'source, T>,
}
