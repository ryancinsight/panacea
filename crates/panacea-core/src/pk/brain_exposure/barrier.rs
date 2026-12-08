use aequitas::{
    Quantity,
    dimension::DivideDimension,
    systems::si::{
        dimensions,
        quantities::{MolarConcentration, VolumetricFlowRate},
    },
};
use eunomia::RealField;

use super::BrainExposureError;
use crate::{
    pk::numeric::Normalized,
    validation::{finite_nonnegative, finite_positive},
};

/// Amount of substance per unit time, in mol/s.
pub type MolarAmountRate<T> =
    Quantity<T, <dimensions::AmountOfSubstance as DivideDimension<dimensions::Time>>::Output>;

/// Reversible passive clearance and an optional outward efflux pathway.
#[derive(Clone, Copy, Debug)]
pub struct BrainBarrier<T: RealField> {
    permeability: Option<Normalized<T>>,
    efflux: CompetitiveEfflux<T>,
}

/// A saturable efflux site with a fixed unbound competitor concentration.
///
/// The tracer occupies a fraction `C_b / (C_b + K_m (1 + I/K_i))`
/// of sites. Every turnover transfers tracer from brain to plasma.
#[derive(Clone, Copy, Debug)]
pub struct CompetitiveEfflux<T: RealField> {
    active: Option<EffluxTerms<T>>,
}

#[derive(Clone, Copy, Debug)]
struct EffluxTerms<T> {
    capacity: Normalized<T>,
    effective_half: Normalized<T>,
}

impl<T: RealField> CompetitiveEfflux<T> {
    /// Construct the efflux site from a capacity and site concentrations.
    ///
    /// # Errors
    /// Rejects invalid capacity, half-saturation, competitor concentration or affinity.
    pub fn new(
        capacity: MolarAmountRate<T>,
        half_saturation: MolarConcentration<T>,
        competitor: MolarConcentration<T>,
        competitor_affinity: MolarConcentration<T>,
    ) -> Result<Self, BrainExposureError> {
        let capacity = capacity.into_base();
        let half_saturation = half_saturation.into_base();
        let competitor = competitor.into_base();
        let affinity = competitor_affinity.into_base();
        if !finite_nonnegative(capacity) {
            return Err(BrainExposureError::EffluxCapacity);
        }
        let half = Normalized::positive(half_saturation)
            .filter(|_| finite_positive(half_saturation))
            .ok_or(BrainExposureError::HalfSaturation)?;
        if !finite_nonnegative(competitor) {
            return Err(BrainExposureError::CompetitorConcentration);
        }
        let affinity = Normalized::positive(affinity)
            .filter(|_| finite_positive(affinity))
            .ok_or(BrainExposureError::CompetitorAffinity)?;
        let effective_half = Normalized::positive(competitor).map_or(half, |inhibitor| {
            half.sum(half.product(inhibitor.quotient(affinity)))
        });
        Ok(Self {
            active: Normalized::positive(capacity).map(|capacity| EffluxTerms {
                capacity,
                effective_half,
            }),
        })
    }

    #[inline]
    fn outward(self, brain: Normalized<T>) -> Option<Normalized<T>> {
        let terms = self.active?;
        Some(
            terms
                .capacity
                .product(brain)
                .quotient(brain.sum(terms.effective_half)),
        )
    }
}

impl<T: RealField> BrainBarrier<T> {
    /// Set the passive clearance and optional saturable efflux.
    ///
    /// # Errors
    /// Rejects negative or nonfinite passive clearance.
    pub fn new(
        permeability: VolumetricFlowRate<T>,
        efflux: Option<CompetitiveEfflux<T>>,
    ) -> Result<Self, BrainExposureError> {
        let permeability = permeability.into_base();
        if !finite_nonnegative(permeability) {
            return Err(BrainExposureError::PassiveClearance);
        }
        Ok(Self {
            permeability: Normalized::positive(permeability),
            efflux: efflux.unwrap_or(CompetitiveEfflux { active: None }),
        })
    }

    #[inline]
    pub(super) fn net_transfer(
        self,
        plasma: impl FnOnce() -> Option<Normalized<T>>,
        brain: impl FnOnce() -> Option<Normalized<T>>,
    ) -> T {
        if self.permeability.is_none() && self.efflux.active.is_none() {
            return T::ZERO;
        }
        let brain = brain();
        let outward = brain.and_then(|brain| self.efflux.outward(brain));
        let (passive_negative, passive) = self.permeability.map_or((false, None), |permeability| {
            let (negative, gradient) = Normalized::difference(plasma(), brain);
            (
                negative,
                gradient.map(|magnitude| magnitude.product(permeability)),
            )
        });
        let (negative, net) = if passive_negative {
            (
                true,
                passive.map_or(outward, |left| {
                    Some(outward.map_or(left, |right| left.sum(right)))
                }),
            )
        } else {
            Normalized::difference(passive, outward)
        };
        net.map_or(T::ZERO, |value| {
            let magnitude = value.into_scalar();
            if negative { -magnitude } else { magnitude }
        })
    }
}
