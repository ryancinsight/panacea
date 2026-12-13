//! A common sampling clock for one-compartment exposure models.
mod clock;
mod scenario;
pub use clock::{ClockError, SamplingClock};
pub use scenario::{ExposureScenario, ScenarioSetError};

use aequitas::systems::si::quantities::Time;
use eunomia::RealField;

use super::CellKillAgent;
use crate::{
    EvidenceKind,
    pk::OneCompartment,
    validation::{finite_nonnegative, has_text},
};

/// Identity and provenance of one tracer model at a shared input origin.
#[derive(Clone, Copy, Debug)]
pub struct TracerExposure<'record, 'source, T: RealField> {
    pub agent: CellKillAgent<'source>,
    pub model: &'record OneCompartment<T>,
    pub source: &'source str,
    /// Evidence for the supplied PK parameters, separate from predicted outputs.
    pub evidence: EvidenceKind,
}

/// Strictly increasing elapsed durations from one common input.
#[derive(Clone, Copy, Debug)]
pub struct ExposureCourse<'record, 'source, T: RealField, const N: usize> {
    pub tracers: &'record [TracerExposure<'record, 'source, T>; N],
    /// Instant of the common model input in the shared time coordinate.
    pub origin: horae::time::Instant<T>,
    /// Each offset is measured from that input, never a step or wall time.
    pub offsets: &'record [Time<T>],
}

/// Invalid exposure course. Indices are zero-based.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CourseError {
    NoTracers,
    EmptySchedule,
    InvalidTime { index: usize },
    UnorderedTime { index: usize },
    MissingSource { agent: usize },
    BlankAgent { agent: usize },
    DuplicateAgent { first: usize, repeated: usize },
}

impl<T: RealField, const N: usize> ExposureCourse<'_, '_, T, N> {
    /// Validate the entire represented schedule and all tracer identities.
    ///
    /// # Errors
    /// Rejects empty input, negative or nonfinite times, duplicates,
    /// reversals, missing provenance and blank or repeated agents.
    #[inline]
    pub fn validate(&self) -> Result<(), CourseError> {
        use CourseError as Error;
        if N == 0 {
            return Err(Error::NoTracers);
        }
        if self.offsets.is_empty() {
            return Err(Error::EmptySchedule);
        }
        for (index, time) in self.offsets.iter().enumerate() {
            if !finite_nonnegative(time.into_base()) {
                return Err(Error::InvalidTime { index });
            }
            if index > 0 && *time <= self.offsets[index - 1] {
                return Err(Error::UnorderedTime { index });
            }
        }
        self.validate_tracers()
    }

    fn validate_tracers(&self) -> Result<(), CourseError> {
        use CourseError as Error;
        for (agent, tracer) in self.tracers.iter().enumerate() {
            if !has_text(tracer.source) {
                return Err(Error::MissingSource { agent });
            }
            if !tracer.agent.has_identity() {
                return Err(Error::BlankAgent { agent });
            }
            if let Some(first) = self.tracers[..agent]
                .iter()
                .position(|prior| prior.agent == tracer.agent)
            {
                return Err(Error::DuplicateAgent {
                    first,
                    repeated: agent,
                });
            }
        }
        Ok(())
    }
}
