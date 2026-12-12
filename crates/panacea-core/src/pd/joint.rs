use aequitas::systems::si::quantities::MolarConcentration;
use eunomia::RealField;

use super::{CellKillExposure, ExposureError};
use crate::{EvidenceKind, validation::has_text};

/// One feasible Cartesian box. Each pair is [lower, upper] in marginal order.
#[derive(Clone, Copy, Debug)]
pub struct ExposureRegion<T: RealField, const N: usize> {
    pub bounds: [[MolarConcentration<T>; 2]; N],
}

/// Which concentrations may occur together, independent of the effect law.
#[derive(Clone, Copy, Debug)]
pub enum ExposureDomain<'a, T: RealField, const N: usize> {
    /// Every combination inside the marginal limits is feasible.
    Cartesian,
    /// Only the union of these boxes is feasible. Singleton boxes encode
    /// discrete observations. There is no interpolation between boxes.
    Regions(&'a [ExposureRegion<T, N>]),
}

/// Matched exposure evidence and the provenance of the joint constraint.
/// No joint confidence level is inferred from marginal statistics.
#[derive(Clone, Copy, Debug)]
pub struct JointExposure<'record, 'source, T: RealField, const N: usize> {
    pub marginals: &'record [CellKillExposure<'source, T>; N],
    pub domain: ExposureDomain<'record, T, N>,
    pub source: &'source str,
    pub evidence: EvidenceKind,
}

/// Invalid joint evidence. Indices are zero-based.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JointExposureError {
    TooFewAgents,
    MissingSource,
    EmptyDomain,
    Marginal {
        agent: usize,
        source: ExposureError,
    },
    DuplicateAgent {
        first: usize,
        repeated: usize,
    },
    /// A bound is unordered, nonfinite or outside the corresponding marginal.
    InvalidRegion {
        region: usize,
        agent: usize,
    },
}

impl<T: RealField, const N: usize> JointExposure<'_, '_, T, N> {
    /// Validate every marginal and every box before any prediction.
    ///
    /// # Errors
    /// Rejects absent provenance, an empty domain, fewer than two agents,
    /// repeated identities, invalid evidence and infeasible constraints.
    #[inline]
    pub fn validate(&self) -> Result<(), JointExposureError> {
        use JointExposureError as Error;
        if N < 2 {
            return Err(Error::TooFewAgents);
        }
        if !has_text(self.source) {
            return Err(Error::MissingSource);
        }
        if matches!(self.domain, ExposureDomain::Regions([])) {
            return Err(Error::EmptyDomain);
        }
        for (agent, record) in self.marginals.iter().enumerate() {
            let [lo, hi] = record
                .bounds()
                .map_err(|source| Error::Marginal { agent, source })?;
            if let Some(first) = self.marginals[..agent]
                .iter()
                .position(|prior| prior.agent == record.agent)
            {
                return Err(Error::DuplicateAgent {
                    first,
                    repeated: agent,
                });
            }
            if let ExposureDomain::Regions(regions) = self.domain {
                for (region, row) in regions.iter().enumerate() {
                    let [left, right] = row.bounds[agent];
                    // The already validated limits are finite. Ordered
                    // containment rejects NaN, infinities and reversed pairs.
                    if !(lo <= left && left <= right && right <= hi) {
                        return Err(Error::InvalidRegion { region, agent });
                    }
                }
            }
        }
        Ok(())
    }
}
