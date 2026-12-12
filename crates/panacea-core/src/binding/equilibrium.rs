use core::borrow::Borrow;

use aequitas::systems::si::quantities::{Dimensionless, MolarConcentration};
use eunomia::RealField;

use crate::{
    Affinity, AffinityError, AssayContext, ConcentrationEstimate, Measure,
    validation::finite_nonnegative,
};

/// An invalid observation or evaluation input for single-site equilibrium binding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindingError {
    /// The source, concentration or assay violates the affinity record contract.
    InvalidAffinity(AffinityError),
    /// The reported endpoint is different from a dissociation constant.
    Measure(Measure),
    /// The dissociation constant was reported as a one-sided limit.
    CensoredKd,
    /// The supplied free ligand concentration is negative or nonfinite.
    InvalidFreeConcentration,
}

/// Single-site equilibrium occupancy for a prescribed free ligand concentration.
///
/// The validated record is borrowed, retaining its compound, target, assay
/// and uncertainty. The evaluation uses the reported central dissociation
/// constant and returns a dimensionless occupied fraction.
#[derive(Debug)]
pub struct EquilibriumBinding<'record, 'source, T: RealField, A = AssayContext<'source, T>> {
    evidence: &'record Affinity<'source, T, A>,
}

impl<'record, 'source, T: RealField, A: Borrow<AssayContext<'source, T>>>
    EquilibriumBinding<'record, 'source, T, A>
{
    /// Validate and borrow an affinity observation with a point K_d.
    ///
    /// # Errors
    /// Returns invalid evidence first, then an incompatible endpoint or a
    /// censored dissociation constant.
    pub fn from_affinity(evidence: &'record Affinity<'source, T, A>) -> Result<Self, BindingError> {
        evidence.validate().map_err(BindingError::InvalidAffinity)?;
        if evidence.measure != Measure::Kd {
            return Err(BindingError::Measure(evidence.measure));
        }
        if matches!(evidence.concentration, ConcentrationEstimate::Limit { .. }) {
            return Err(BindingError::CensoredKd);
        }
        Ok(Self { evidence })
    }

    /// Return the original validated affinity observation.
    #[must_use]
    #[inline]
    pub const fn evidence(&self) -> &'record Affinity<'source, T, A> {
        self.evidence
    }

    /// Evaluate L / (K_d + L) for the concentration of free ligand at the site.
    ///
    /// At equilibrium `K_d = [R][L]/[RL]`. Dividing `[RL]` by total receptor
    /// `[R] + [RL]` gives this fraction. The bounded ratio form avoids overflow
    /// of the sum even when both inputs are near the scalar maximum.
    ///
    /// # Errors
    /// Rejects a negative or nonfinite concentration.
    #[inline]
    pub fn occupancy_at(
        &self,
        free_ligand: MolarConcentration<T>,
    ) -> Result<Dimensionless<T>, BindingError> {
        let ligand = free_ligand.into_base();
        if !finite_nonnegative(ligand) {
            return Err(BindingError::InvalidFreeConcentration);
        }
        if ligand == T::ZERO {
            return Ok(Dimensionless::from_base(T::ZERO));
        }

        let kd = self.evidence.concentration.reference_value().into_base();
        let occupied_is_smaller = ligand <= kd;
        let ratio = if occupied_is_smaller {
            ligand / kd
        } else {
            kd / ligand
        };
        let smaller_fraction = ratio / (T::ONE + ratio);
        let occupancy = if occupied_is_smaller {
            smaller_fraction
        } else {
            T::ONE - smaller_fraction
        };
        Ok(Dimensionless::from_base(occupancy))
    }
}
