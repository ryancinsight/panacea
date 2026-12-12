use core::borrow::Borrow;

use aequitas::systems::si::quantities::MolarConcentration;
use eunomia::RealField;

use crate::{
    AffinityError, AssayContext, AssayMethod, ConcentrationEstimate, Measure,
    numeric::{Normalized, SaturatingFlux},
    validation::{finite_nonnegative, has_text},
};

use super::{MolarConcentrationRate, TurnoverFit};

/// The first failed check when qualifying a turnover fit or computing an initial rate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnzymeKineticsError<'source> {
    InvalidEvidence(AffinityError),
    Measure(Measure),
    CensoredMichaelisConstant,
    Method(Option<AssayMethod<'source>>),
    SubstrateIdentity,
    InhibitedAssay,
    MissingEnzymeBasis,
    Turnover,
    TurnoverUncertainty,
    SubstrateConcentration,
    EnzymeConcentration,
    /// The scalar provider could not normalize a validated positive value.
    ScalarRange,
    /// The computed initial rate overflows the native scalar.
    RateOverflow,
}

/// An allocation-free, single-substrate Michaelis–Menten initial-rate model.
///
/// The model borrows the fit and caches the scaled turnover terms in native precision.
#[derive(Clone, Copy, Debug)]
pub struct MichaelisMenten<'record, 'source, T: RealField, A = AssayContext<'source, T>> {
    fit: &'record TurnoverFit<'record, 'source, T, A>,
    active: Option<SaturatingFlux<T>>,
}

impl<'record, 'source, T: RealField, A: Borrow<AssayContext<'source, T>>>
    MichaelisMenten<'record, 'source, T, A>
{
    /// Qualify a point Michaelis constant and a turnover number from one enzyme assay.
    ///
    /// # Errors
    /// Rejects invalid evidence, unsupported endpoints or assay conditions, and
    /// invalid turnover estimates or uncertainty.
    pub fn from_fit(
        fit: &'record TurnoverFit<'record, 'source, T, A>,
    ) -> Result<Self, EnzymeKineticsError<'source>> {
        let record = fit.michaelis_constant;
        record
            .validate()
            .map_err(EnzymeKineticsError::InvalidEvidence)?;
        if record.measure != Measure::Km {
            return Err(EnzymeKineticsError::Measure(record.measure));
        }
        let ConcentrationEstimate::Point { estimate, .. } = record.concentration else {
            return Err(EnzymeKineticsError::CensoredMichaelisConstant);
        };
        let assay = record.assay.borrow();
        if assay.method != Some(AssayMethod::EnzymeActivity) {
            return Err(EnzymeKineticsError::Method(assay.method));
        }
        if !assay.conditions.matches_single_substrate(record.compound) {
            return Err(EnzymeKineticsError::SubstrateIdentity);
        }
        if assay.conditions.inhibition_mode.is_some() || !assay.conditions.inhibitors.is_empty() {
            return Err(EnzymeKineticsError::InhibitedAssay);
        }
        if !has_text(fit.turnover.enzyme_basis) {
            return Err(EnzymeKineticsError::MissingEnzymeBasis);
        }
        let turnover = fit.turnover.estimate.into_base();
        if !finite_nonnegative(turnover) {
            return Err(EnzymeKineticsError::Turnover);
        }
        if fit
            .turnover
            .uncertainty
            .is_some_and(|spread| !finite_nonnegative(spread.magnitude()))
        {
            return Err(EnzymeKineticsError::TurnoverUncertainty);
        }
        let half =
            Normalized::positive(estimate.into_base()).ok_or(EnzymeKineticsError::ScalarRange)?;
        let active = if turnover == T::ZERO {
            None
        } else {
            let turnover =
                Normalized::positive(turnover).ok_or(EnzymeKineticsError::ScalarRange)?;
            Some(SaturatingFlux::new(turnover, half))
        };
        Ok(Self { fit, active })
    }
}

impl<'record, 'source, T: RealField, A> MichaelisMenten<'record, 'source, T, A> {
    /// Return the original fit, including the assay, enzyme basis and uncertainty.
    #[must_use]
    #[inline]
    pub fn evidence(&self) -> &'record TurnoverFit<'record, 'source, T, A> {
        self.fit
    }

    /// Evaluate E * kcat * S / (Km + S) in mol/(m³·s).
    ///
    /// The enzyme concentration uses the fit's stated basis.
    ///
    /// # Errors
    /// Rejects a negative or nonfinite input, scalar normalization failure,
    /// or a final rate that overflows the scalar.
    #[inline]
    pub fn initial_rate(
        &self,
        substrate: MolarConcentration<T>,
        enzyme: MolarConcentration<T>,
    ) -> Result<MolarConcentrationRate<T>, EnzymeKineticsError<'source>> {
        let substrate = substrate.into_base();
        let enzyme = enzyme.into_base();
        if !finite_nonnegative(substrate) {
            return Err(EnzymeKineticsError::SubstrateConcentration);
        }
        if !finite_nonnegative(enzyme) {
            return Err(EnzymeKineticsError::EnzymeConcentration);
        }
        let Some(active) = self
            .active
            .filter(|_| substrate > T::ZERO && enzyme > T::ZERO)
        else {
            return Ok(MolarConcentrationRate::from_base(T::ZERO));
        };
        let substrate = Normalized::positive(substrate).ok_or(EnzymeKineticsError::ScalarRange)?;
        let enzyme = Normalized::positive(enzyme).ok_or(EnzymeKineticsError::ScalarRange)?;
        let rate = active.bounded_at(substrate).product(enzyme).into_scalar();
        if !rate.is_finite() {
            return Err(EnzymeKineticsError::RateOverflow);
        }
        Ok(MolarConcentrationRate::from_base(rate))
    }
}
