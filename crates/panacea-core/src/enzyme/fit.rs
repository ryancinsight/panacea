use aequitas::systems::si::quantities::CatalyticActivityConcentration;
use eunomia::RealField;

use crate::{Affinity, AssayContext, EvidenceKind};

/// Assay semantic marker for events on the reported enzyme basis.
pub type CatalyticTurnover = aequitas::dimension::TurnoverRateSemantics;

/// Turnovers per second. Use `TurnoverRate::from_base` for a source
/// reporting inverse seconds. Aequitas adds the SI exponents on
/// multiplication by enzyme molarity, yielding amount per volume per time
/// with no unit or scalar conversion.
pub type TurnoverRate<T> = aequitas::systems::si::quantities::TurnoverRate<T>;

/// Change in molar concentration per unit time, in mol/(m³·s).
pub type MolarConcentrationRate<T> = CatalyticActivityConcentration<T>;

/// Source-reported uncertainty of the turnover number on its stated enzyme basis.
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::Frequency;
/// use panacea_core::enzyme::TurnoverUncertainty;
/// let _ = TurnoverUncertainty::StandardError(Frequency::from_base(0.5_f64));
/// ```
#[derive(Clone, Copy, Debug)]
pub enum TurnoverUncertainty<T: RealField> {
    StandardDeviation(TurnoverRate<T>),
    StandardError(TurnoverRate<T>),
    /// Symmetric spread with an unspecified statistic.
    ReportedSpread(TurnoverRate<T>),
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
///
/// A sampling frequency cannot be substituted for the estimate.
///
/// ```compile_fail,E0308
/// use aequitas::systems::si::quantities::Frequency;
/// use panacea_core::enzyme::TurnoverNumber;
/// fn replace(fit: &mut TurnoverNumber<'_, f64>, sampling: Frequency) {
///     fit.estimate = sampling;
/// }
/// ```
#[derive(Clone, Copy, Debug)]
pub struct TurnoverNumber<'source, T: RealField> {
    pub estimate: TurnoverRate<T>,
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
