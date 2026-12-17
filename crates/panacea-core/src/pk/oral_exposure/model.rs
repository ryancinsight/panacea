use aequitas::{
    Quantity,
    dimension::MultiplyDimension,
    systems::si::{
        dimensions,
        quantities::{
            AmountOfSubstance, Dimensionless, FirstOrderRateConstant, MolarConcentration, Volume,
        },
    },
};
use eunomia::RealField;

use crate::validation::{finite_nonnegative, finite_positive, finite_unit_interval};
use crate::{
    numeric::Normalized,
    pk::numeric::{fractional_concentration, scaled_concentration},
};

/// Coordinate count of the Horae state and derivative.
pub const STATE_LEN: usize = 4;

/// Molar concentration integrated over time, in mol·s/m³.
pub type MolarExposure<T> =
    Quantity<T, <dimensions::MolarConcentration as MultiplyDimension<dimensions::Time>>::Output>;

/// Invalid model input or unrepresentable evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OralExposureError {
    /// The absorption rate must be finite and nonnegative.
    AbsorptionRate,
    /// The elimination rate must be finite and nonnegative.
    EliminationRate,
    /// The plasma volume must be finite and strictly positive.
    Volume,
    /// The unbound fraction must be finite and in [0, 1].
    UnboundFraction,
    /// The initial depot amount must be finite and nonnegative.
    InitialAmount,
    /// The state and derivative must contain all four coordinates.
    Shape,
    /// A state coordinate is negative or nonfinite.
    State {
        /// The index in the documented state order.
        index: usize,
    },
    /// The finite absorption rate and depot amount produce an overflowing flux.
    AbsorptionFlux,
    /// The finite elimination rate and plasma amount produce an overflowing flux.
    EliminationFlux,
    /// The unbound plasma concentration exceeds the scalar range.
    FreeConcentrationOutOfRange,
}

/// Named absorption and elimination constants for one oral tracer.
///
/// [`OralExposure::new`] takes this struct, so `k_a` and `k_e` are written
/// by field name. Both values are [`FirstOrderRateConstant`]s. A frequency
/// does not type-check.
#[derive(Clone, Copy, Debug)]
pub struct OralRates<T: RealField> {
    /// First-order depot absorption constant, `k_a`.
    pub absorption: FirstOrderRateConstant<T>,
    /// First-order plasma elimination constant, `k_e`.
    pub elimination: FirstOrderRateConstant<T>,
}

/// First-order depot input into one well-mixed, fixed-volume plasma compartment.
#[derive(Clone, Copy, Debug)]
pub struct OralExposure<T: RealField> {
    pub(super) absorption: FirstOrderRateConstant<T>,
    pub(super) elimination: FirstOrderRateConstant<T>,
    volume: Volume<T>,
    unbound_fraction: Dimensionless<T>,
}

/// Typed observations derived from the current Horae state.
#[derive(Clone, Copy, Debug)]
pub struct OralExposureState<T: RealField> {
    /// Amount remaining in the absorption depot.
    pub depot_amount: AmountOfSubstance<T>,
    /// Total amount in plasma, including the bound fraction.
    pub plasma_amount: AmountOfSubstance<T>,
    /// Cumulative amount eliminated from plasma.
    pub eliminated_amount: AmountOfSubstance<T>,
    /// Current unbound plasma molar concentration.
    pub unbound_plasma: MolarConcentration<T>,
    /// Cumulative unbound plasma concentration-time integral.
    pub unbound_exposure: MolarExposure<T>,
}

impl<T: RealField> OralExposure<T> {
    /// Set the named rates, plasma volume and constant unbound fraction.
    ///
    /// Absorption and elimination are fields of [`OralRates`]. Passing the
    /// two constants as adjacent arguments does not type-check.
    ///
    /// ```compile_fail,E0308
    /// use aequitas::systems::si::quantities::{Dimensionless, FirstOrderRateConstant, Volume};
    /// use panacea_core::pk::oral_exposure::OralExposure;
    /// let absorption = FirstOrderRateConstant::from_base(1.0_f64);
    /// let elimination = FirstOrderRateConstant::from_base(0.1);
    /// let _ = OralExposure::new(
    ///     absorption,
    ///     elimination,
    ///     Volume::from_base(1.0),
    ///     Dimensionless::from_base(1.0),
    /// );
    /// ```
    ///
    /// # Errors
    /// Rejects invalid rates, volume or fraction.
    pub fn new(
        rates: OralRates<T>,
        volume: Volume<T>,
        unbound_fraction: Dimensionless<T>,
    ) -> Result<Self, OralExposureError> {
        let OralRates {
            absorption,
            elimination,
        } = rates;
        if !finite_nonnegative(*absorption.as_base()) {
            return Err(OralExposureError::AbsorptionRate);
        }
        if !finite_nonnegative(*elimination.as_base()) {
            return Err(OralExposureError::EliminationRate);
        }
        if !finite_positive(*volume.as_base()) {
            return Err(OralExposureError::Volume);
        }
        let fraction = *unbound_fraction.as_base();
        if !finite_unit_interval(fraction) {
            return Err(OralExposureError::UnboundFraction);
        }
        Ok(Self {
            absorption,
            elimination,
            volume,
            unbound_fraction,
        })
    }

    /// Place a single initial amount in the depot and zero the other states.
    ///
    /// # Errors
    /// Rejects a negative or nonfinite amount.
    pub fn initial_state(
        &self,
        amount: AmountOfSubstance<T>,
    ) -> Result<[T; STATE_LEN], OralExposureError> {
        let depot = amount.into_base();
        if !finite_nonnegative(depot) {
            return Err(OralExposureError::InitialAmount);
        }
        Ok([depot, T::ZERO, T::ZERO, T::ZERO])
    }

    /// Interpret the model state and report the free concentration and exposure.
    ///
    /// # Errors
    /// Rejects an invalid state or an unrepresentable concentration.
    pub fn observe(
        &self,
        state: &[T; STATE_LEN],
    ) -> Result<OralExposureState<T>, OralExposureError> {
        validate_state(state)?;
        let [depot, plasma, eliminated, exposure] = *state;
        Ok(OralExposureState {
            depot_amount: AmountOfSubstance::from_base(depot),
            plasma_amount: AmountOfSubstance::from_base(plasma),
            eliminated_amount: AmountOfSubstance::from_base(eliminated),
            unbound_plasma: MolarConcentration::from_base(self.unbound_plasma(plasma)?),
            unbound_exposure: MolarExposure::from_base(exposure),
        })
    }

    #[inline]
    pub(super) fn unbound_plasma(&self, plasma: T) -> Result<T, OralExposureError> {
        fractional_concentration(
            plasma,
            *self.unbound_fraction.as_base(),
            *self.volume.as_base(),
        )
        .ok_or(OralExposureError::FreeConcentrationOutOfRange)
    }

    #[inline]
    pub(in crate::pk) fn scaled_unbound_plasma(&self, plasma: T) -> Option<Normalized<T>> {
        scaled_concentration(
            plasma,
            *self.unbound_fraction.as_base(),
            *self.volume.as_base(),
        )
    }
}

#[inline]
pub(super) fn validate_state<T: RealField>(
    state: &[T; STATE_LEN],
) -> Result<(), OralExposureError> {
    match state.iter().position(|&value| !finite_nonnegative(value)) {
        Some(index) => Err(OralExposureError::State { index }),
        None => Ok(()),
    }
}
