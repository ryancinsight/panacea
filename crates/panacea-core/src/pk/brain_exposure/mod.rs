//! Unbound brain exposure with reversible passive transfer and competitive efflux.
//!
//! The Horae state appends brain amount in mol and unbound brain AUC in
//! mol·s/m³ to the four oral exposure coordinates. See the
//! [reference model](https://github.com/ryancinsight/panacea/blob/main/docs/brain-exposure-reference.md)
//! for the balance, units and limiting cases.

mod barrier;
mod system;

pub use barrier::{BrainBarrier, CompetitiveEfflux, MolarAmountRate};

use aequitas::systems::si::quantities::{
    AmountOfSubstance, Dimensionless, MolarConcentration, Volume,
};
use eunomia::RealField;

use super::{
    numeric::fractional_concentration,
    oral_exposure::{self, MolarExposure, OralExposure, OralExposureError, OralExposureState},
};
use crate::validation::{finite_nonnegative, finite_positive};

/// Coordinate count of the Horae state and derivative.
pub const STATE_LEN: usize = oral_exposure::STATE_LEN + 2;
const BRAIN_AMOUNT: usize = oral_exposure::STATE_LEN;
const BRAIN_AUC: usize = BRAIN_AMOUNT + 1;

/// Invalid model input or unrepresentable evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrainExposureError {
    /// An error from the oral model in the first four coordinates.
    Oral(OralExposureError),
    /// Brain volume must be positive and finite.
    Volume,
    /// The brain unbound fraction must be finite and in [0, 1].
    UnboundFraction,
    /// Passive clearance must be finite and nonnegative.
    PassiveClearance,
    /// Efflux capacity must be finite and nonnegative.
    EffluxCapacity,
    /// The tracer's half-saturation concentration must be positive and finite.
    HalfSaturation,
    /// Unbound competitor concentration must be finite and nonnegative.
    CompetitorConcentration,
    /// The competitor's dissociation concentration must be positive and finite.
    CompetitorAffinity,
    /// State and derivative slices must contain all six coordinates.
    Shape,
    /// A brain state coordinate is negative or nonfinite.
    State {
        /// The index in the documented state order.
        index: usize,
    },
    /// Unbound brain concentration exceeds the scalar range.
    FreeConcentrationOutOfRange,
    /// Net barrier transfer exceeds the scalar range.
    BarrierFlux,
    /// Plasma's rate with the barrier transfer exceeds the scalar range.
    PlasmaRate,
}

/// Fixed-volume brain exposure model coupled to a first-order oral tracer.
#[derive(Clone, Copy, Debug)]
pub struct BrainExposure<T: RealField> {
    oral: OralExposure<T>,
    brain_volume: Volume<T>,
    brain_unbound_fraction: Dimensionless<T>,
    barrier: BrainBarrier<T>,
}

/// Typed instantaneous observations and cumulative exposure.
#[derive(Clone, Copy, Debug)]
pub struct BrainExposureState<T: RealField> {
    /// Depot, plasma, and eliminated amounts, plasma concentration and plasma AUC.
    pub oral: OralExposureState<T>,
    /// Total amount in brain, including the bound fraction.
    pub brain_amount: AmountOfSubstance<T>,
    /// Unbound brain concentration.
    pub unbound_brain: MolarConcentration<T>,
    /// Unbound brain concentration-time integral.
    pub unbound_exposure: MolarExposure<T>,
}

impl<T: RealField> BrainExposure<T> {
    /// Couple oral exposure to a fixed brain volume and unbound fraction.
    ///
    /// # Errors
    /// Rejects invalid volume or fraction.
    pub fn new(
        oral: OralExposure<T>,
        brain_volume: Volume<T>,
        brain_unbound_fraction: Dimensionless<T>,
        barrier: BrainBarrier<T>,
    ) -> Result<Self, BrainExposureError> {
        if !finite_positive(*brain_volume.as_base()) {
            return Err(BrainExposureError::Volume);
        }
        let fraction = *brain_unbound_fraction.as_base();
        if !finite_nonnegative(fraction) || fraction > T::ONE {
            return Err(BrainExposureError::UnboundFraction);
        }
        Ok(Self {
            oral,
            brain_volume,
            brain_unbound_fraction,
            barrier,
        })
    }

    /// Place the initial tracer amount in the depot.
    ///
    /// # Errors
    /// Rejects a negative or nonfinite depot amount.
    pub fn initial_state(
        &self,
        amount: AmountOfSubstance<T>,
    ) -> Result<[T; STATE_LEN], BrainExposureError> {
        let [depot, plasma, eliminated, exposure] = self
            .oral
            .initial_state(amount)
            .map_err(BrainExposureError::Oral)?;
        Ok([depot, plasma, eliminated, exposure, T::ZERO, T::ZERO])
    }

    /// Report the typed plasma and brain states in SI units.
    ///
    /// # Errors
    /// Rejects an invalid state or an unrepresentable concentration.
    pub fn observe(
        &self,
        state: &[T; STATE_LEN],
    ) -> Result<BrainExposureState<T>, BrainExposureError> {
        let [depot, plasma, eliminated, plasma_auc, amount, exposure] = *state;
        let oral = self
            .oral
            .observe(&[depot, plasma, eliminated, plasma_auc])
            .map_err(BrainExposureError::Oral)?;
        let concentration = self.unbound_brain(amount, exposure)?;
        Ok(BrainExposureState {
            oral,
            brain_amount: AmountOfSubstance::from_base(amount),
            unbound_brain: MolarConcentration::from_base(concentration),
            unbound_exposure: MolarExposure::from_base(exposure),
        })
    }

    #[inline]
    fn unbound_brain(&self, amount: T, exposure: T) -> Result<T, BrainExposureError> {
        if !finite_nonnegative(amount) {
            return Err(BrainExposureError::State {
                index: BRAIN_AMOUNT,
            });
        }
        if !finite_nonnegative(exposure) {
            return Err(BrainExposureError::State { index: BRAIN_AUC });
        }
        fractional_concentration(
            amount,
            *self.brain_unbound_fraction.as_base(),
            *self.brain_volume.as_base(),
        )
        .ok_or(BrainExposureError::FreeConcentrationOutOfRange)
    }
}
