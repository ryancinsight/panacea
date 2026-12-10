use aequitas::{Quantity, dimension::DivideDimension, systems::si::dimensions};
use eunomia::RealField;

use crate::{Affinity, AssayContext, EvidenceKind};

/// Amount of substance per unit time, in mol/s.
pub type MolarAmountRate<T> =
    Quantity<T, <dimensions::AmountOfSubstance as DivideDimension<dimensions::Time>>::Output>;

/// A source-reported capacity uncertainty in mol/s on the same specimen basis.
#[derive(Clone, Copy, Debug)]
pub enum CapacityUncertainty<T: RealField> {
    StandardDeviation(MolarAmountRate<T>),
    StandardError(MolarAmountRate<T>),
    /// A symmetric spread for which the source does not identify the statistic.
    ReportedSpread(MolarAmountRate<T>),
}

impl<T: RealField> CapacityUncertainty<T> {
    pub(super) fn magnitude(self) -> T {
        match self {
            Self::StandardDeviation(value)
            | Self::StandardError(value)
            | Self::ReportedSpread(value) => value.into_base(),
        }
    }
}

/// Maximum rate on a stated experimental normalization basis.
#[derive(Clone, Copy, Debug)]
pub struct UptakeCapacity<'source, T: RealField> {
    pub estimate: MolarAmountRate<T>,
    pub uncertainty: Option<CapacityUncertainty<T>>,
    /// The specimen represented by the molar amount, such as one expression oocyte.
    pub basis: &'source str,
    pub evidence: EvidenceKind,
}

/// Parameters from the same initial-uptake assay and rate law.
#[derive(Clone, Copy, Debug)]
pub struct UptakeFit<'record, 'source, T: RealField, A = AssayContext<'source, T>> {
    /// The source, target, substrate and conditions for both parameters.
    pub half_saturation: &'record Affinity<'source, T, A>,
    pub capacity: UptakeCapacity<'source, T>,
}
