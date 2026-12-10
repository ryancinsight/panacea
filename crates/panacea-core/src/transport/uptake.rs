use core::borrow::Borrow;

use aequitas::systems::si::quantities::MolarConcentration;
use eunomia::RealField;

use crate::{
    AffinityError, AssayContext, AssayMethod, ConcentrationEstimate, Measure,
    numeric::Normalized,
    validation::{finite_nonnegative, has_text},
};

use super::{MolarAmountRate, UptakeFit, saturation::SaturatingFlux};

/// The first failed check when constructing or evaluating a saturable uptake model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UptakeError<'source> {
    InvalidEvidence(AffinityError),
    Measure(Measure),
    CensoredHalfSaturation,
    Method(Option<AssayMethod<'source>>),
    SubstrateIdentity,
    MissingCapacityBasis,
    Capacity,
    CapacityUncertainty,
    DonorConcentration,
    /// The scalar provider could not normalize a validated positive value.
    ScalarRange,
}

/// A one-site, zero-trans initial uptake model under the fit's assay conditions.
///
/// The model borrows its evidence and caches the scaled terms in native scalar precision.
#[derive(Clone, Copy, Debug)]
pub struct SaturableUptake<'record, 'source, T: RealField, A = AssayContext<'source, T>> {
    fit: &'record UptakeFit<'record, 'source, T, A>,
    active: Option<SaturatingFlux<T>>,
}

impl<'record, 'source, T: RealField, A: Borrow<AssayContext<'source, T>>>
    SaturableUptake<'record, 'source, T, A>
{
    /// Qualify a point half-saturation estimate and capacity from one uptake assay.
    ///
    /// # Errors
    /// Returns the first invalid field in the evidence, endpoint, assay or capacity.
    pub fn from_fit(
        fit: &'record UptakeFit<'record, 'source, T, A>,
    ) -> Result<Self, UptakeError<'source>> {
        let record = fit.half_saturation;
        record.validate().map_err(UptakeError::InvalidEvidence)?;
        if record.measure != Measure::Km {
            return Err(UptakeError::Measure(record.measure));
        }
        let ConcentrationEstimate::Point { estimate, .. } = record.concentration else {
            return Err(UptakeError::CensoredHalfSaturation);
        };
        let assay = record.assay.borrow();
        if assay.method != Some(AssayMethod::SubstrateUptake) {
            return Err(UptakeError::Method(assay.method));
        }
        match assay.conditions.substrates {
            [] => {}
            [substrate] if substrate.compound == record.compound => {}
            _ => return Err(UptakeError::SubstrateIdentity),
        }
        let capacity = fit.capacity.estimate.into_base();
        if !has_text(fit.capacity.basis) {
            return Err(UptakeError::MissingCapacityBasis);
        }
        if !finite_nonnegative(capacity) {
            return Err(UptakeError::Capacity);
        }
        if fit
            .capacity
            .uncertainty
            .is_some_and(|uncertainty| !finite_nonnegative(uncertainty.magnitude()))
        {
            return Err(UptakeError::CapacityUncertainty);
        }
        let half = Normalized::positive(estimate.into_base()).ok_or(UptakeError::ScalarRange)?;
        let active = if capacity == T::ZERO {
            None
        } else {
            let capacity = Normalized::positive(capacity).ok_or(UptakeError::ScalarRange)?;
            Some(SaturatingFlux::new(capacity, half))
        };
        Ok(Self { fit, active })
    }
}

impl<'record, 'source, T: RealField, A> SaturableUptake<'record, 'source, T, A> {
    /// Return the original fit, including its assay and uncertainty.
    #[must_use]
    #[inline]
    pub fn evidence(&self) -> &'record UptakeFit<'record, 'source, T, A> {
        self.fit
    }

    /// Evaluate `Vmax * C / (Km + C)` at a finite, nonnegative donor concentration.
    ///
    /// The result lies between zero and the capacity on the fit's specimen basis.
    ///
    /// # Errors
    /// Returns an error for an invalid donor or a scalar normalization failure.
    #[inline]
    pub fn rate_at(
        &self,
        donor: MolarConcentration<T>,
    ) -> Result<MolarAmountRate<T>, UptakeError<'source>> {
        let donor = donor.into_base();
        if !finite_nonnegative(donor) {
            return Err(UptakeError::DonorConcentration);
        }
        let Some(active) = self.active.filter(|_| donor > T::ZERO) else {
            return Ok(MolarAmountRate::from_base(T::ZERO));
        };
        let donor = Normalized::positive(donor).ok_or(UptakeError::ScalarRange)?;
        let rate = active.at(donor).into_scalar();
        let capacity = self.fit.capacity.estimate.into_base();
        // Rounding of the scaled product and quotient may overshoot the exact bound.
        let rate = if rate > capacity { capacity } else { rate };
        Ok(MolarAmountRate::from_base(rate))
    }
}
