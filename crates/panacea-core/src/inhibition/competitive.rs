use core::borrow::Borrow;

use aequitas::systems::si::quantities::{Dimensionless, MolarConcentration};
use eunomia::RealField;

use crate::{
    Affinity, AffinityError, AssayContext, ConcentrationEstimate, InhibitionMode, Measure,
    numeric::Normalized,
    validation::{finite_nonnegative, finite_positive},
};

/// Competitive-inhibition evidence or evaluation failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InhibitionError {
    /// The inhibition evidence violates the affinity record contract.
    InvalidInhibitorEvidence(AffinityError),
    /// The substrate evidence violates the affinity record contract.
    InvalidSubstrateEvidence(AffinityError),
    /// The inhibitor observation reports an endpoint other than K_i.
    InhibitorMeasure(Measure),
    /// The substrate observation reports an endpoint other than K_m.
    SubstrateMeasure(Measure),
    /// The K_i is censored.
    CensoredInhibitor,
    /// The K_m is censored.
    CensoredSubstrate,
    /// The inhibitor observation does not report competitive inhibition.
    Mode(Option<InhibitionMode>),
    /// The inhibitor and substrate observations identify different targets.
    TargetIdentity,
    /// The inhibitor assay must identify the same single substrate as the K_m record.
    SubstrateIdentity,
    /// The records report different temperatures or pH values.
    AssayConditions,
    /// The free substrate concentration must be finite and strictly positive.
    InvalidSubstrateConcentration,
    /// The free inhibitor concentration must be finite and nonnegative.
    InvalidInhibitorConcentration,
    /// The scalar cannot normalize a positive concentration.
    ScalarRange,
}

/// Complementary initial-rate fractions relative to the uninhibited rate.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActivityFractions<T: RealField> {
    /// Fraction of the uninhibited rate remaining.
    pub remaining: Dimensionless<T>,
    /// Fraction of the uninhibited rate suppressed by competition.
    pub inhibited: Dimensionless<T>,
}

/// Reversible competition under single-substrate Michaelis–Menten assumptions.
///
/// The two point records stay borrowed, including their assay and uncertainty.
/// The calculation evaluates the central estimates. Both modeled concentrations
/// are free concentrations at the reaction site.
#[derive(Debug)]
pub struct CompetitiveInhibition<
    'record,
    'source,
    T: RealField,
    I = AssayContext<'source, T>,
    S = AssayContext<'source, T>,
> {
    inhibitor: &'record Affinity<'source, T, I>,
    substrate: &'record Affinity<'source, T, S>,
}

impl<'record, 'source, T, I, S> CompetitiveInhibition<'record, 'source, T, I, S>
where
    T: RealField,
    I: Borrow<AssayContext<'source, T>>,
    S: Borrow<AssayContext<'source, T>>,
{
    /// Validate and pair an uncensored competitive K_i and substrate K_m.
    ///
    /// The caller establishes applicability of the enzyme model and
    /// compatibility of conditions beyond the checked identities, mode,
    /// and reported temperature and pH.
    ///
    /// # Errors
    /// Rejects invalid evidence, incorrect or censored endpoints, absent
    /// or unsupported inhibition mode, and inconsistent evidence pairs.
    pub fn from_affinities(
        inhibitor: &'record Affinity<'source, T, I>,
        substrate: &'record Affinity<'source, T, S>,
    ) -> Result<Self, InhibitionError> {
        inhibitor
            .validate()
            .map_err(InhibitionError::InvalidInhibitorEvidence)?;
        substrate
            .validate()
            .map_err(InhibitionError::InvalidSubstrateEvidence)?;
        if inhibitor.measure != Measure::Ki {
            return Err(InhibitionError::InhibitorMeasure(inhibitor.measure));
        }
        if substrate.measure != Measure::Km {
            return Err(InhibitionError::SubstrateMeasure(substrate.measure));
        }
        if matches!(inhibitor.concentration, ConcentrationEstimate::Limit { .. }) {
            return Err(InhibitionError::CensoredInhibitor);
        }
        if matches!(substrate.concentration, ConcentrationEstimate::Limit { .. }) {
            return Err(InhibitionError::CensoredSubstrate);
        }
        let inhibitor_conditions = &inhibitor.assay.borrow().conditions;
        let substrate_conditions = &substrate.assay.borrow().conditions;
        if inhibitor_conditions.inhibition_mode != Some(InhibitionMode::Competitive) {
            return Err(InhibitionError::Mode(inhibitor_conditions.inhibition_mode));
        }
        if inhibitor.target != substrate.target {
            return Err(InhibitionError::TargetIdentity);
        }
        if !matches!(inhibitor_conditions.substrates, [identified] if identified.compound == substrate.compound)
        {
            return Err(InhibitionError::SubstrateIdentity);
        }
        if inhibitor_conditions
            .temperature
            .zip(substrate_conditions.temperature)
            .is_some_and(|(left, right)| left != right)
            || inhibitor_conditions
                .ph
                .zip(substrate_conditions.ph)
                .is_some_and(|(left, right)| left != right)
        {
            return Err(InhibitionError::AssayConditions);
        }
        Ok(Self {
            inhibitor,
            substrate,
        })
    }

    /// Original validated K_i and K_m observations, in that order.
    #[must_use]
    #[inline]
    pub const fn evidence(
        &self,
    ) -> (
        &'record Affinity<'source, T, I>,
        &'record Affinity<'source, T, S>,
    ) {
        (self.inhibitor, self.substrate)
    }

    /// Evaluate complementary fractions of the uninhibited initial rate.
    ///
    /// For positive substrate, cancelling the shared positive numerator
    /// of the Michaelis–Menten rates yields B/(B+H) and H/(B+H),
    /// with B = K_m + S and H = K_m I / K_i. Evaluate each quotient
    /// on the normalized lattice to avoid overflow and preserve small fractions.
    ///
    /// # Errors
    /// Rejects zero or invalid substrate, invalid inhibitor, or a scalar
    /// that cannot normalize a positive input.
    #[inline]
    pub fn activity_at(
        &self,
        free_substrate: MolarConcentration<T>,
        free_inhibitor: MolarConcentration<T>,
    ) -> Result<ActivityFractions<T>, InhibitionError> {
        let substrate = free_substrate.into_base();
        let inhibitor = free_inhibitor.into_base();
        if !finite_positive(substrate) {
            return Err(InhibitionError::InvalidSubstrateConcentration);
        }
        if !finite_nonnegative(inhibitor) {
            return Err(InhibitionError::InvalidInhibitorConcentration);
        }
        if inhibitor == T::ZERO {
            return Ok(ActivityFractions {
                remaining: Dimensionless::from_base(T::ONE),
                inhibited: Dimensionless::from_base(T::ZERO),
            });
        }

        let (ki, km) = self.evidence();
        let normalized = |value| Normalized::positive(value).ok_or(InhibitionError::ScalarRange);
        let ki = normalized(ki.concentration.reference_value().into_base())?;
        let km = normalized(km.concentration.reference_value().into_base())?;
        let base = km.sum(normalized(substrate)?);
        let penalty = km.product(normalized(inhibitor)?.quotient(ki));

        let remaining_is_smaller =
            (base.exponent, base.significand) <= (penalty.exponent, penalty.significand);
        let ratio = if remaining_is_smaller {
            base.quotient(penalty)
        } else {
            penalty.quotient(base)
        };
        let ratio = ratio.into_scalar();
        let (smaller, larger) = if ratio <= T::EPSILON {
            // For small r, r/(1+r) = r - r² + r³/(1+r).
            // A fused update avoids premature rounding of 1+r to one.
            let smaller = ratio.scalar_fmadd(-ratio, ratio);
            (smaller, T::ONE - smaller)
        } else {
            let denominator = T::ONE + ratio;
            (ratio / denominator, T::ONE / denominator)
        };
        let (remaining, inhibited) = if remaining_is_smaller {
            (smaller, larger)
        } else {
            (larger, smaller)
        };
        Ok(ActivityFractions {
            remaining: Dimensionless::from_base(remaining),
            inhibited: Dimensionless::from_base(inhibited),
        })
    }
}
