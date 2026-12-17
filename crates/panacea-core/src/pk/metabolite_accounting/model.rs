use aequitas::systems::si::quantities::{
    AmountOfSubstance, Dimensionless, FirstOrderRateConstant, MolarConcentration, Volume,
};
use eunomia::RealField;

use crate::{
    pk::{
        brain_exposure::{self, BrainExposure, BrainExposureError, BrainExposureState},
        numeric::fractional_concentration,
        oral_exposure::MolarExposure,
    },
    validation::{finite_nonnegative, finite_positive, finite_unit_interval},
};

pub(super) const AMOUNT: usize = brain_exposure::STATE_LEN;
pub(super) const ELIMINATED: usize = AMOUNT + 1;
pub(super) const EXPOSURE: usize = ELIMINATED + 1;

/// Coordinate count of the Horae state and derivative.
pub const STATE_LEN: usize = EXPOSURE + 1;

/// Invalid model input or unrepresentable evaluation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetaboliteError {
    /// The parent model rejected a parameter, state, or flux.
    Parent(BrainExposureError),
    /// The molar formation yield must be finite and in [0, 1].
    YieldFraction,
    /// The first-order elimination rate must be finite and nonnegative.
    EliminationRate,
    /// The metabolite volume must be finite and strictly positive.
    Volume,
    /// The unbound metabolite fraction must be finite and in [0, 1].
    UnboundFraction,
    /// State and derivative slices must have all nine coordinates.
    Shape,
    /// An appended metabolite coordinate is negative or nonfinite.
    State {
        /// Index in the documented state order.
        index: usize,
    },
    /// Unbound metabolite concentration exceeds the scalar range.
    FreeConcentrationOutOfRange,
    /// Metabolite elimination exceeds the scalar range.
    EliminationFlux,
}

/// Fixed-volume primary metabolite with constant one-to-one molar yield.
///
/// A fraction of the existing parent's removal forms this metabolite.
/// Its remaining amount and the two loss ledgers conserve molar tracer
/// equivalents together with the parent's depot, plasma and brain.
#[derive(Clone, Copy, Debug)]
pub struct MetaboliteAccounting<T: RealField> {
    pub(super) parent: BrainExposure<T>,
    pub(super) yield_fraction: Dimensionless<T>,
    pub(super) elimination: FirstOrderRateConstant<T>,
    volume: Volume<T>,
    unbound_fraction: Dimensionless<T>,
}

/// Typed observations from the parent and metabolite state.
#[derive(Clone, Copy, Debug)]
pub struct MetaboliteState<T: RealField> {
    /// Parent exposure and total parent removal, including converted parent.
    pub parent: BrainExposureState<T>,
    /// Cumulative parent lost without forming the accounted metabolite.
    pub unconverted_parent: AmountOfSubstance<T>,
    /// Total circulating metabolite, including the bound fraction.
    pub metabolite_amount: AmountOfSubstance<T>,
    /// Cumulative metabolite eliminated from circulation.
    pub eliminated_metabolite: AmountOfSubstance<T>,
    /// Current unbound metabolite concentration.
    pub unbound_metabolite: MolarConcentration<T>,
    /// Cumulative unbound metabolite concentration-time integral.
    pub unbound_exposure: MolarExposure<T>,
}

impl<T: RealField> MetaboliteAccounting<T> {
    /// Add one circulating metabolite to the parent exposure model.
    ///
    /// The elimination constant is an Aequitas [`FirstOrderRateConstant`].
    /// A frequency does not type-check.
    ///
    /// ```compile_fail,E0308
    /// use aequitas::systems::si::quantities::{Dimensionless, Frequency, Volume};
    /// use panacea_core::pk::brain_exposure::BrainExposure;
    /// use panacea_core::pk::metabolite_accounting::MetaboliteAccounting;
    /// fn reject(parent: BrainExposure<f64>, rate: Frequency<f64>) {
    ///     let _ = MetaboliteAccounting::new(
    ///         parent,
    ///         Dimensionless::from_base(1.0),
    ///         rate,
    ///         Volume::from_base(1.0),
    ///         Dimensionless::from_base(1.0),
    ///     );
    /// }
    /// ```
    ///
    /// # Errors
    /// Rejects an invalid yield, elimination rate, volume, or unbound fraction.
    pub fn new(
        parent: BrainExposure<T>,
        yield_fraction: Dimensionless<T>,
        elimination: FirstOrderRateConstant<T>,
        volume: Volume<T>,
        unbound_fraction: Dimensionless<T>,
    ) -> Result<Self, MetaboliteError> {
        if !finite_unit_interval(*yield_fraction.as_base()) {
            return Err(MetaboliteError::YieldFraction);
        }
        if !finite_nonnegative(*elimination.as_base()) {
            return Err(MetaboliteError::EliminationRate);
        }
        if !finite_positive(*volume.as_base()) {
            return Err(MetaboliteError::Volume);
        }
        if !finite_unit_interval(*unbound_fraction.as_base()) {
            return Err(MetaboliteError::UnboundFraction);
        }
        Ok(Self {
            parent,
            yield_fraction,
            elimination,
            volume,
            unbound_fraction,
        })
    }

    /// Place the tracer in the parent depot with zero initial metabolite.
    ///
    /// # Errors
    /// Rejects a negative or nonfinite initial amount.
    pub fn initial_state(
        &self,
        amount: AmountOfSubstance<T>,
    ) -> Result<[T; STATE_LEN], MetaboliteError> {
        let mut state = [T::ZERO; STATE_LEN];
        let parent = self
            .parent
            .initial_state(amount)
            .map_err(MetaboliteError::Parent)?;
        state[..brain_exposure::STATE_LEN].copy_from_slice(&parent);
        Ok(state)
    }

    /// Interpret the state and project its unconverted parent ledger.
    ///
    /// # Errors
    /// Rejects invalid coordinates or an unrepresentable free concentration.
    pub fn observe(&self, state: &[T; STATE_LEN]) -> Result<MetaboliteState<T>, MetaboliteError> {
        let parent_state = state
            .first_chunk::<{ brain_exposure::STATE_LEN }>()
            .ok_or(MetaboliteError::Shape)?;
        let parent = self
            .parent
            .observe(parent_state)
            .map_err(MetaboliteError::Parent)?;
        let concentration = self.unbound_metabolite(state)?;
        let unconverted =
            (T::ONE - *self.yield_fraction.as_base()) * parent.oral.eliminated_amount.into_base();
        Ok(MetaboliteState {
            parent,
            unconverted_parent: AmountOfSubstance::from_base(unconverted),
            metabolite_amount: AmountOfSubstance::from_base(state[AMOUNT]),
            eliminated_metabolite: AmountOfSubstance::from_base(state[ELIMINATED]),
            unbound_metabolite: MolarConcentration::from_base(concentration),
            unbound_exposure: MolarExposure::from_base(state[EXPOSURE]),
        })
    }

    #[inline]
    pub(super) fn unbound_metabolite(&self, state: &[T; STATE_LEN]) -> Result<T, MetaboliteError> {
        if let Some(offset) = state[AMOUNT..]
            .iter()
            .position(|&value| !finite_nonnegative(value))
        {
            return Err(MetaboliteError::State {
                index: AMOUNT + offset,
            });
        }
        fractional_concentration(
            state[AMOUNT],
            *self.unbound_fraction.as_base(),
            *self.volume.as_base(),
        )
        .ok_or(MetaboliteError::FreeConcentrationOutOfRange)
    }
}
