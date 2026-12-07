//! First-order depot absorption and unbound plasma exposure for an abstract tracer.
//!
//! The Horae state contains depot, plasma and eliminated amounts in mol,
//! followed by cumulative unbound exposure in mol·s/m³. Each amount rate
//! is an internal flux posted once to a debit and once to a credit.

mod system;

use aequitas::{
    Quantity,
    dimension::MultiplyDimension,
    systems::si::{
        dimensions,
        quantities::{AmountOfSubstance, Dimensionless, Frequency, MolarConcentration, Volume},
    },
};
use eunomia::RealField;

use super::numeric::{ScaledProduct, normal_floor};
use crate::validation::{finite_nonnegative, finite_positive};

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

/// First-order depot input into one well-mixed, fixed-volume plasma compartment.
#[derive(Clone, Copy, Debug)]
pub struct OralExposure<T: RealField> {
    absorption: Frequency<T>,
    elimination: Frequency<T>,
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
    /// Set the two rates, plasma volume and constant unbound fraction.
    ///
    /// # Errors
    /// Rejects invalid rates, volume or fraction.
    pub fn new(
        absorption: Frequency<T>,
        elimination: Frequency<T>,
        volume: Volume<T>,
        unbound_fraction: Dimensionless<T>,
    ) -> Result<Self, OralExposureError> {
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
        if !finite_nonnegative(fraction) || fraction > T::ONE {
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
    fn unbound_plasma(&self, plasma: T) -> Result<T, OralExposureError> {
        let fraction = *self.unbound_fraction.as_base();
        let volume = *self.volume.as_base();
        let unbound = fraction * plasma;
        // The fraction lies in [0, 1], so the product cannot overflow. A
        // positive subnormal product can lose precision before division.
        let concentration =
            if unbound >= normal_floor::<T>() || fraction == T::ZERO || plasma == T::ZERO {
                unbound / volume
            } else {
                ScaledProduct::positive(fraction, plasma)
                    .and_then(|amount| amount.divided_by(volume))
                    .ok_or(OralExposureError::FreeConcentrationOutOfRange)?
            };
        if !concentration.is_finite() {
            return Err(OralExposureError::FreeConcentrationOutOfRange);
        }
        Ok(concentration)
    }
}

#[inline]
fn validate_state<T: RealField>(state: &[T; STATE_LEN]) -> Result<(), OralExposureError> {
    match state.iter().position(|&value| !finite_nonnegative(value)) {
        Some(index) => Err(OralExposureError::State { index }),
        None => Ok(()),
    }
}
