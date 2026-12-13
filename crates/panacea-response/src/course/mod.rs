//! Fixed assay predictions at a shared series of absolute elapsed times.
mod sample;
mod scenario;
pub use sample::{ResponseSample, SampleError, SampleFailure};
pub use scenario::{
    CooperativeScenarios, DeclineError, MaximumDecline, PairedChange, PairedChangeError,
    ResponseScenarios, ScenarioEnvelope, ScenarioPoint, ScenarioRange, ScenarioResponseError,
    ScenarioSampleError, ScenarioTrajectory,
};

use eunomia::RealField;
use panacea_core::pd::{CourseError, ExposureCourse};

use crate::{
    DirectCellKill,
    direct::{PanelMismatch, match_panel},
};

/// Structural failure detected before any time point is evaluated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResponseCourseError {
    Exposure(CourseError),
    AssayMismatch { agent: usize },
    AgentMismatch { agent: usize },
}

/// One fixed set of direct fits linked to a validated tracer schedule.
/// Each sample represents a fresh assay at its modeled concentrations.
/// No biological state is carried from one time to another.
#[derive(Clone, Copy, Debug)]
pub struct ResponseCourse<'record, 'source, T: RealField, const N: usize> {
    models: &'record [DirectCellKill<'record, 'source, T>; N],
    exposure: &'record ExposureCourse<'record, 'source, T, N>,
}

impl<'record, 'source, T: RealField, const N: usize> ResponseCourse<'record, 'source, T, N> {
    /// Bind tracers to fits in the same order. The caller establishes a
    /// common time origin and applicability of the compartment concentrations.
    ///
    /// # Errors
    /// Rejects a malformed schedule or tracer record, different assay
    /// records and mismatched agents or source-scoped labels.
    pub fn new(
        models: &'record [DirectCellKill<'record, 'source, T>; N],
        exposure: &'record ExposureCourse<'record, 'source, T, N>,
    ) -> Result<Self, ResponseCourseError> {
        exposure.validate().map_err(ResponseCourseError::Exposure)?;
        Self::match_fits(models, exposure)?;
        Ok(Self { models, exposure })
    }

    fn match_fits(
        models: &[DirectCellKill<'_, '_, T>; N],
        exposure: &ExposureCourse<'_, '_, T, N>,
    ) -> Result<(), ResponseCourseError> {
        match_panel(models, exposure.tracers, |record| {
            (record.agent, record.source)
        })
        .map_err(|error| match error {
            PanelMismatch::Assay(agent) => ResponseCourseError::AssayMismatch { agent },
            PanelMismatch::Agent(agent) => ResponseCourseError::AgentMismatch { agent },
        })
    }

    /// Fixed fits and their original assay records.
    pub const fn models(&self) -> &'record [DirectCellKill<'record, 'source, T>; N] {
        self.models
    }

    /// Original clock, tracer models and their evidence.
    pub const fn exposure(&self) -> &'record ExposureCourse<'record, 'source, T, N> {
        self.exposure
    }

    /// Evaluate on demand, with one result per scheduled time. Errors are
    /// local to a sample. Collect into a Result to stop at the first error.
    /// Since each time uses the same initial condition, omitting or
    /// revisiting other times cannot change a prediction.
    #[inline]
    pub fn samples(
        self,
    ) -> impl DoubleEndedIterator<
        Item = Result<ResponseSample<'record, 'source, T, N>, SampleError<T>>,
    > + ExactSizeIterator {
        self.exposure
            .offsets
            .iter()
            .copied()
            .enumerate()
            .map(move |(index, elapsed)| self.evaluate(index, elapsed))
    }
}

#[cfg(feature = "stages")]
pub use scenario::stages;
