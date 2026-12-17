//! Analytical one-compartment mass balance for an abstract research tracer.
use aequitas::systems::si::quantities::{
    AmountOfSubstance, FirstOrderRateConstant, MolarConcentration, Time, Volume,
};
use eunomia::RealField;

#[cfg(feature = "compartment-pk")]
pub mod brain_exposure;
#[cfg(feature = "compartment-pk")]
pub mod compartment;
mod decay;
#[cfg(feature = "compartment-pk")]
pub mod metabolite_accounting;
mod numeric;
#[cfg(feature = "compartment-pk")]
pub mod oral_exposure;
mod scaled_decay;
mod underflow;

use crate::validation::{finite_nonnegative, finite_positive};

use numeric::normal_floor;

/// An invalid model input or an unrepresentable result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PkError {
    /// The initial amount must be finite and nonnegative.
    InitialAmount,
    /// The well-mixed volume must be finite and strictly positive.
    Volume,
    /// The first-order elimination rate must be finite and nonnegative.
    EliminationRate,
    /// Elapsed time must be finite and nonnegative.
    ElapsedTime,
    /// The computed concentration is outside the scalar range.
    ConcentrationOutOfRange,
}

/// Constant-volume, well-mixed compartment after a single instantaneous input.
///
/// With no further input, remaining amount solves dA/dt = -k A.
/// This is an analytical reference model, not a clinical dosing tool.
#[derive(Clone, Copy, Debug)]
pub struct OneCompartment<T: RealField> {
    initial: AmountOfSubstance<T>,
    volume: Volume<T>,
    rate: FirstOrderRateConstant<T>,
}

/// State of the one-compartment reference model.
#[derive(Clone, Copy, Debug)]
pub struct CompartmentState<T: RealField> {
    /// Amount still in the compartment.
    pub remaining: AmountOfSubstance<T>,
    /// Cumulative amount eliminated from the compartment.
    pub eliminated: AmountOfSubstance<T>,
    /// Molar concentration in the well-mixed compartment.
    pub concentration: MolarConcentration<T>,
}

impl<T: RealField> OneCompartment<T> {
    /// Set initial amount, volume, and first-order elimination rate.
    ///
    /// The rate is an Aequitas [`FirstOrderRateConstant`], stored as s⁻¹.
    /// A frequency, including hertz, does not type-check, and neither does a
    /// nuclear decay constant. [`FirstOrderRateConstant::from_half_life`]
    /// builds `k` from a half-life. `PerMinute` and `PerHour` read clinical
    /// min⁻¹ and h⁻¹ values.
    ///
    /// ```compile_fail,E0308
    /// use aequitas::systems::si::quantities::{AmountOfSubstance, Frequency, Volume};
    /// use aequitas::systems::si::units::Kilohertz;
    /// use panacea_core::pk::OneCompartment;
    /// let acoustic = Frequency::from_unit::<Kilohertz>(1.0_f64);
    /// let _ = OneCompartment::new(
    ///     AmountOfSubstance::from_base(1.0),
    ///     Volume::from_base(1.0),
    ///     acoustic,
    /// );
    /// ```
    ///
    /// ```compile_fail,E0308
    /// use aequitas::systems::si::quantities::{AmountOfSubstance, DecayConstant, Volume};
    /// use panacea_core::pk::OneCompartment;
    /// let nuclear = DecayConstant::from_base(1.0e-3_f64);
    /// let _ = OneCompartment::new(
    ///     AmountOfSubstance::from_base(1.0),
    ///     Volume::from_base(1.0),
    ///     nuclear,
    /// );
    /// ```
    ///
    /// # Errors
    /// Returns an error for nonfinite inputs, negative amounts or rates, or nonpositive volume.
    pub fn new(
        initial: AmountOfSubstance<T>,
        volume: Volume<T>,
        rate: FirstOrderRateConstant<T>,
    ) -> Result<Self, PkError> {
        let (a, v, k) = (initial.into_base(), volume.into_base(), rate.into_base());
        if !finite_nonnegative(a) {
            return Err(PkError::InitialAmount);
        }
        if !finite_positive(v) {
            return Err(PkError::Volume);
        }
        if !finite_nonnegative(k) {
            return Err(PkError::EliminationRate);
        }
        Ok(Self {
            initial,
            volume,
            rate,
        })
    }

    /// Input amount before elimination, including a genuine zero control.
    #[must_use]
    pub const fn initial_amount(&self) -> AmountOfSubstance<T> {
        self.initial
    }

    /// Evaluate the closed-form mass balance at elapsed time.
    ///
    /// # Errors
    /// Returns an error for invalid time or unrepresentable concentration.
    #[inline]
    pub fn at(&self, elapsed: Time<T>) -> Result<CompartmentState<T>, PkError> {
        let t = elapsed.into_base();
        if !finite_nonnegative(t) {
            return Err(PkError::ElapsedTime);
        }
        let a = self.initial.into_base();
        let k = self.rate.into_base();
        let v = self.volume.into_base();
        let x = k * t;
        // For the supported IEEE formats, 4 / MAX lies in the first normal
        // binade. Use its exponent to recover the exact subnormal lattice.
        let normal_floor = normal_floor::<T>();
        let (remaining, eliminated, concentration) = if x == T::ZERO {
            if (a > T::ZERO) & (k > T::ZERO) & (t > T::ZERO) {
                underflow::amounts(a, k, t, v, normal_floor)
            } else {
                // Multiplication retains the existing signed-zero result.
                (a, a * x, a / v)
            }
        } else if x < normal_floor && a > T::ZERO {
            // A nonzero product of validated inputs implies both are positive.
            underflow::amounts(a, k, t, v, normal_floor)
        } else {
            regular_amounts(a, v, k, t, x, normal_floor)
        };
        if !concentration.is_finite() {
            return Err(PkError::ConcentrationOutOfRange);
        }
        Ok(CompartmentState {
            remaining: AmountOfSubstance::from_base(remaining),
            eliminated: AmountOfSubstance::from_base(eliminated),
            concentration: MolarConcentration::from_base(concentration),
        })
    }
}

#[inline]
fn regular_amounts<T: RealField>(a: T, v: T, k: T, t: T, x: T, normal_floor: T) -> (T, T, T) {
    // Even binary64 MAX / min_subnormal is below 2^2098. A rounded
    // product at least 4096 implies exact decay below 2^-4095, so
    // remaining amount and concentration both round to zero.
    if x >= T::from_f64(4096.0) {
        let remaining = a * T::ZERO;
        return (remaining, a, remaining);
    }
    let (decay, loss, error) = decay::fractions(k, t, x);
    let remaining = a * decay;
    let eliminated = a * loss;
    if a == T::ZERO || remaining >= normal_floor && decay >= normal_floor {
        return (remaining, eliminated, remaining / v);
    }
    let error = error.unwrap_or_else(|| decay::product_error(k, t, x));
    let (remaining, concentration) = scaled_decay::remaining_and_concentration(a, v, x, error);
    (remaining, eliminated, concentration)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_half_lives_and_mass_balance() {
        let model = OneCompartment::new(
            AmountOfSubstance::from_base(8.0_f64),
            Volume::from_base(4.0),
            FirstOrderRateConstant::from_base(core::f64::consts::LN_2),
        )
        .unwrap();
        let initial = model.at(Time::from_base(0.0)).unwrap();
        assert_eq!(initial.concentration.into_base(), 2.0);
        assert_eq!(initial.eliminated.into_base(), 0.0);
        let after = model.at(Time::from_base(2.0)).unwrap();
        assert!((after.remaining.into_base() - 2.0).abs() < 1e-14);
        assert!((after.eliminated.into_base() - 6.0).abs() < 1e-14);
        assert!((after.concentration.into_base() - 0.5).abs() < 1e-14);
        assert!((after.remaining.into_base() + after.eliminated.into_base() - 8.0).abs() < 1e-14);
    }

    #[test]
    fn tiny_elapsed_time_retains_nonzero_elimination() {
        let model = OneCompartment::new(
            AmountOfSubstance::from_base(1.0_f32),
            Volume::from_base(1.0),
            FirstOrderRateConstant::from_base(1.0),
        )
        .unwrap();
        let after = model.at(Time::from_base(1e-9)).unwrap();
        assert!((after.eliminated.into_base() - 1e-9).abs() < 1e-15);
        assert_eq!(after.remaining.into_base(), 1.0);
    }

    #[test]
    fn zero_elimination_and_invalid_time() {
        let model = OneCompartment::new(
            AmountOfSubstance::from_base(4.0_f64),
            Volume::from_base(2.0),
            FirstOrderRateConstant::from_base(0.0),
        )
        .unwrap();
        assert_eq!(
            model
                .at(Time::from_base(f64::MAX))
                .unwrap()
                .concentration
                .into_base(),
            2.0
        );
        for t in [-1.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                model.at(Time::from_base(t)),
                Err(PkError::ElapsedTime)
            ));
        }
    }

    #[test]
    fn rejects_invalid_inputs_and_unrepresentable_concentration() {
        for x in [-1.0, f64::NAN, f64::INFINITY] {
            assert!(matches!(
                OneCompartment::new(
                    AmountOfSubstance::from_base(x),
                    Volume::from_base(1.0),
                    FirstOrderRateConstant::from_base(1.0)
                ),
                Err(PkError::InitialAmount)
            ));
            assert!(matches!(
                OneCompartment::new(
                    AmountOfSubstance::from_base(1.0),
                    Volume::from_base(1.0),
                    FirstOrderRateConstant::from_base(x)
                ),
                Err(PkError::EliminationRate)
            ));
        }
        assert!(matches!(
            OneCompartment::new(
                AmountOfSubstance::from_base(1.0_f64),
                Volume::from_base(0.0),
                FirstOrderRateConstant::from_base(1.0)
            ),
            Err(PkError::Volume)
        ));
        let model = OneCompartment::new(
            AmountOfSubstance::from_base(f64::MAX),
            Volume::from_base(0.5),
            FirstOrderRateConstant::from_base(f64::MAX),
        )
        .unwrap();
        assert!(matches!(
            model.at(Time::from_base(0.0)),
            Err(PkError::ConcentrationOutOfRange)
        ));
        let late = model.at(Time::from_base(2.0)).unwrap();
        assert_eq!(late.remaining.into_base(), 0.0);
        assert_eq!(late.eliminated.into_base(), f64::MAX);
    }

    #[test]
    fn representable_results_survive_underflow_of_intermediates() {
        let model = OneCompartment::new(
            AmountOfSubstance::from_base(700.0_f64.exp()),
            Volume::from_base(1.0),
            FirstOrderRateConstant::from_base(1.0),
        )
        .unwrap();
        let remaining = model
            .at(Time::from_base(750.0))
            .unwrap()
            .remaining
            .into_base();
        assert!((remaining / (-50.0_f64).exp() - 1.0).abs() < 1e-12);

        let model = OneCompartment::new(
            AmountOfSubstance::from_base(1e-300_f64),
            Volume::from_base(1e-300),
            FirstOrderRateConstant::from_base(1.0),
        )
        .unwrap();
        let state = model.at(Time::from_base(100.0)).unwrap();
        assert_eq!(state.remaining.into_base(), 0.0);
        assert!((state.concentration.into_base() / (-100.0_f64).exp() - 1.0).abs() < 1e-12);

        let model = OneCompartment::new(
            AmountOfSubstance::from_base(1e300_f64),
            Volume::from_base(1.0),
            FirstOrderRateConstant::from_base(1e-200),
        )
        .unwrap();
        let eliminated = model
            .at(Time::from_base(1e-200))
            .unwrap()
            .eliminated
            .into_base();
        assert!((eliminated / 1e-100 - 1.0).abs() < 1e-12);
    }

    #[test]
    fn subnormal_amount_does_not_round_concentration_f64() {
        let tiny = f64::from_bits(1);
        let model = OneCompartment::new(
            AmountOfSubstance::from_base(tiny),
            Volume::from_base(tiny),
            FirstOrderRateConstant::from_base(1.0),
        )
        .unwrap();
        let state = model.at(Time::from_base((4.0_f64 / 3.0).ln())).unwrap();
        assert_eq!(state.remaining.into_base(), tiny);
        assert_eq!(state.eliminated.into_base(), 0.0);
        assert!(
            (state.concentration.into_base() - 0.75).abs() < 4.0 * f64::EPSILON,
            "{:?}",
            state.concentration
        );
    }

    #[test]
    fn subnormal_amount_does_not_round_concentration_f32() {
        let tiny = f32::from_bits(1);
        let model = OneCompartment::new(
            AmountOfSubstance::from_base(tiny),
            Volume::from_base(tiny),
            FirstOrderRateConstant::from_base(1.0),
        )
        .unwrap();
        let state = model.at(Time::from_base((4.0_f32 / 3.0).ln())).unwrap();
        assert_eq!(state.remaining.into_base(), tiny);
        assert_eq!(state.eliminated.into_base(), 0.0);
        assert!(
            (state.concentration.into_base() - 0.75).abs() < 4.0 * f32::EPSILON,
            "{:?}",
            state.concentration
        );
    }

    #[test]
    fn subnormal_decay_does_not_round_a_well_scaled_result() {
        let amount = 2.0_f64.powi(1000);
        let model = OneCompartment::new(
            AmountOfSubstance::from_base(amount),
            Volume::from_base(1.0),
            FirstOrderRateConstant::from_base(1.0),
        )
        .unwrap();
        let elapsed = 1074.0 * core::f64::consts::LN_2 - 0.75_f64.ln();
        let expected = 0.75 * 2.0_f64.powi(-74);
        let state = model.at(Time::from_base(elapsed)).unwrap();
        assert!((state.remaining.into_base() / expected - 1.0).abs() < 1e-12);
        assert!((state.concentration.into_base() / expected - 1.0).abs() < 1e-12);
    }

    #[test]
    fn half_life_and_per_time_units_match_the_base_si_rate() {
        use aequitas::{
            systems::si::{
                quantities::Frequency,
                units::{Hour, Minute, One, PerHour, PerMinute},
            },
            unit::Quotient,
        };

        assert_eq!(
            FirstOrderRateConstant::from_half_life(Time::from_base(1.0_f64)).into_base(),
            core::f64::consts::LN_2
        );
        assert_eq!(
            FirstOrderRateConstant::from_half_life(Time::from_base(1.0_f32)).into_base(),
            core::f32::consts::LN_2
        );

        let amount = AmountOfSubstance::from_base(8.0_f64);
        let volume = Volume::from_base(4.0);
        let by_half_life = FirstOrderRateConstant::from_half_life(Time::from_base(1.0));
        let by_ln2 = FirstOrderRateConstant::from_base(core::f64::consts::LN_2);
        let typed = OneCompartment::new(amount, volume, by_half_life).unwrap();
        let base = OneCompartment::new(amount, volume, by_ln2).unwrap();
        for seconds in [0.0, 1.0, 2.0] {
            let left = typed.at(Time::from_base(seconds)).unwrap();
            let right = base.at(Time::from_base(seconds)).unwrap();
            assert_eq!(left.remaining.into_base(), right.remaining.into_base());
            assert_eq!(left.eliminated.into_base(), right.eliminated.into_base());
            assert_eq!(
                left.concentration.into_base(),
                right.concentration.into_base()
            );
        }

        let per_minute = FirstOrderRateConstant::from_unit::<PerMinute>(0.01_f64);
        let legacy = Frequency::from_unit::<Quotient<One, Minute>>(0.01);
        assert_eq!(per_minute.into_base(), legacy.into_base());
        let from_unit = OneCompartment::new(amount, volume, per_minute).unwrap();
        let from_legacy = OneCompartment::new(
            amount,
            volume,
            FirstOrderRateConstant::from_base(legacy.into_base()),
        )
        .unwrap();
        let at_fifteen_minutes = Time::from_unit::<Minute>(15.0);
        let left = from_unit.at(at_fifteen_minutes).unwrap();
        let right = from_legacy.at(at_fifteen_minutes).unwrap();
        assert_eq!(left.remaining.into_base(), right.remaining.into_base());
        assert_eq!(left.eliminated.into_base(), right.eliminated.into_base());
        assert_eq!(
            left.concentration.into_base(),
            right.concentration.into_base()
        );

        let per_hour = FirstOrderRateConstant::from_unit::<PerHour>(1.0);
        assert_eq!(
            per_hour.mean_life().into_base(),
            Time::from_unit::<Hour>(1.0).into_base()
        );
        let one_per_minute = FirstOrderRateConstant::from_unit::<PerMinute>(1.0);
        assert_eq!(
            one_per_minute.mean_life().into_base(),
            Time::from_unit::<Minute>(1.0).into_base()
        );
    }
}
