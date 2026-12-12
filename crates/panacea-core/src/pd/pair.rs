//! Continuous rectangular exposure evidence for one pair of readouts.
use super::{CellKillExposure, ExposureError};
use crate::{
    EvidenceKind,
    validation::{finite_nonnegative, has_text},
};
use aequitas::systems::si::quantities::Time;
use eunomia::RealField;

/// Two ordered blocks of concentration intervals. All combinations of
/// concentrations across both offsets and all agents must be feasible.
/// Use named PK scenarios instead if the admissible paths are coupled.
#[derive(Clone, Copy, Debug)]
pub struct ExposurePair<'r, 's, T: RealField, const N: usize> {
    /// Elapsed durations from a common input event, in subtraction order
    /// [origin, destination]. Neither duration is a step size.
    pub offsets: [Time<T>; 2],
    pub marginals: [&'r [CellKillExposure<'s, T>; N]; 2],
    /// Provenance of the complete rectangular domain.
    pub source: &'s str,
    pub evidence: EvidenceKind,
}

/// Failure to qualify a paired domain. All indices start at zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairError {
    NoAgents,
    MissingSource,
    Offsets,
    Marginal {
        offset: usize,
        agent: usize,
        source: ExposureError,
    },
    DuplicateAgent {
        first: usize,
        repeated: usize,
    },
    AgentMismatch {
        agent: usize,
    },
}

impl<T: RealField, const N: usize> ExposurePair<'_, '_, T, N> {
    /// Validate every interval before computing any response.
    ///
    /// # Errors
    /// Rejects empty input, missing sources, nonfinite, negative or equal
    /// offsets, invalid uncertainty and unmatched or repeated agents.
    pub fn validate(&self) -> Result<(), PairError> {
        if N == 0 {
            return Err(PairError::NoAgents);
        }
        if !has_text(self.source) {
            return Err(PairError::MissingSource);
        }
        if self.offsets[0] == self.offsets[1]
            || self
                .offsets
                .iter()
                .any(|t| !finite_nonnegative(t.into_base()))
        {
            return Err(PairError::Offsets);
        }
        let [start, end] = self.marginals;
        for (agent, (a, b)) in start.iter().zip(end).enumerate() {
            for (offset, record) in [a, b].into_iter().enumerate() {
                record.bounds().map_err(|source| PairError::Marginal {
                    offset,
                    agent,
                    source,
                })?;
            }
            if let Some(first) = start[..agent]
                .iter()
                .position(|prior| prior.agent == a.agent)
            {
                return Err(PairError::DuplicateAgent {
                    first,
                    repeated: agent,
                });
            }
            if !a.agent.matches(a.source, b.agent, b.source) {
                return Err(PairError::AgentMismatch { agent });
            }
        }
        Ok(())
    }
}
