//! Analytical one-compartment mass balance for an abstract research tracer.
use aequitas::systems::si::quantities::{
    AmountOfSubstance, Frequency, MolarConcentration, Time, Volume,
};
use eunomia::RealField;

use crate::validation::{finite_nonnegative, finite_positive};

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
    rate: Frequency<T>,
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
    /// Set initial amount, volume, and first-order elimination rate (inverse seconds in SI).
    ///
    /// # Errors
    /// Returns an error for nonfinite inputs, negative amounts or rates, or nonpositive volume.
    pub fn new(
        initial: AmountOfSubstance<T>,
        volume: Volume<T>,
        rate: Frequency<T>,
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

    /// Evaluate the closed-form mass balance at elapsed time.
    ///
    /// # Errors
    /// Returns an error for invalid time or unrepresentable concentration.
    pub fn at(&self, elapsed: Time<T>) -> Result<CompartmentState<T>, PkError> {
        let t = elapsed.into_base();
        if !finite_nonnegative(t) {
            return Err(PkError::ElapsedTime);
        }
        let a = self.initial.into_base();
        let k = self.rate.into_base();
        let v = self.volume.into_base();
        let x = k * t;
        let decay = (-x).exp();
        // Eunomia's RealField implementations use binary32 or binary64. For
        // these IEEE formats 4 / MAX is a conservative normal-value floor.
        let normal_floor = T::from_f64(4.0) / T::max_value();
        let remaining = if a > T::ZERO && decay < normal_floor {
            (a.ln() - x).exp()
        } else {
            a * decay
        };
        // Avoid cancellation in 1 - exp(-x). Below the normal floor
        // its first-order term is sufficient, but multiplying by the
        // rounded k*t could magnify its lost bits into a normal result.
        let eliminated = if a > T::ZERO && k > T::ZERO && t > T::ZERO && x < normal_floor {
            let (small, large) = if k < t { (k, t) } else { (t, k) };
            let scaled = a * small;
            if scaled.is_finite() && scaled >= normal_floor {
                scaled * large
            } else {
                let scaled = a * large;
                if scaled.is_finite() && scaled >= normal_floor {
                    scaled * small
                } else {
                    (a.ln() + k.ln() + t.ln()).exp()
                }
            }
        } else {
            a * -(-x).exp_m1()
        };
        // A rounded subnormal remaining amount can lose most of its
        // significant bits even when concentration is well scaled.
        let concentration =
            if a == T::ZERO || x == T::ZERO || remaining >= normal_floor && decay >= normal_floor {
                remaining / v
            } else {
                let initial_concentration = a / v;
                if initial_concentration.is_finite() && initial_concentration >= normal_floor {
                    if decay >= normal_floor {
                        initial_concentration * decay
                    } else {
                        (initial_concentration.ln() - x).exp()
                    }
                } else {
                    (a.ln() - v.ln() - x).exp()
                }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_half_lives_and_mass_balance() {
        let model = OneCompartment::new(
            AmountOfSubstance::from_base(8.0_f64),
            Volume::from_base(4.0),
            Frequency::from_base(core::f64::consts::LN_2),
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
            Frequency::from_base(1.0),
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
            Frequency::from_base(0.0),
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
                    Frequency::from_base(1.0)
                ),
                Err(PkError::InitialAmount)
            ));
            assert!(matches!(
                OneCompartment::new(
                    AmountOfSubstance::from_base(1.0),
                    Volume::from_base(1.0),
                    Frequency::from_base(x)
                ),
                Err(PkError::EliminationRate)
            ));
        }
        assert!(matches!(
            OneCompartment::new(
                AmountOfSubstance::from_base(1.0_f64),
                Volume::from_base(0.0),
                Frequency::from_base(1.0)
            ),
            Err(PkError::Volume)
        ));
        let model = OneCompartment::new(
            AmountOfSubstance::from_base(f64::MAX),
            Volume::from_base(0.5),
            Frequency::from_base(f64::MAX),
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
            Frequency::from_base(1.0),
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
            Frequency::from_base(1.0),
        )
        .unwrap();
        let state = model.at(Time::from_base(100.0)).unwrap();
        assert_eq!(state.remaining.into_base(), 0.0);
        assert!((state.concentration.into_base() / (-100.0_f64).exp() - 1.0).abs() < 1e-12);

        let model = OneCompartment::new(
            AmountOfSubstance::from_base(1e300_f64),
            Volume::from_base(1.0),
            Frequency::from_base(1e-200),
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
            Frequency::from_base(1.0),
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
            Frequency::from_base(1.0),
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
            Frequency::from_base(1.0),
        )
        .unwrap();
        let elapsed = 1074.0 * core::f64::consts::LN_2 - 0.75_f64.ln();
        let expected = 0.75 * 2.0_f64.powi(-74);
        let state = model.at(Time::from_base(elapsed)).unwrap();
        assert!((state.remaining.into_base() / expected - 1.0).abs() < 1e-12);
        assert!((state.concentration.into_base() / expected - 1.0).abs() < 1e-12);
    }
}
