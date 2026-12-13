//! Fixed direct fits bound to one validated tracer schedule.
use eunomia::RealField;
use panacea_core::pd::{CourseError, ExposureCourse};

use super::{ResponseSample, SampleError};
use crate::{
    DirectCellKill,
    direct::{PanelMismatch, match_panel},
};

/// Structural failure detected before any time point is evaluated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResponseCourseError {
    /// The schedule or a tracer record failed validation.
    Exposure(CourseError),
    /// All fits must borrow the same assay record.
    AssayMismatch {
        /// First agent whose fit borrows a different assay record.
        agent: usize,
    },
    /// Tracers must match the fits, including the source of a reported label.
    AgentMismatch {
        /// First agent whose tracer does not match its fit.
        agent: usize,
    },
}

/// One fixed set of direct fits linked to a validated tracer schedule.
/// Each sample represents a fresh assay at its modeled concentrations.
/// No biological state is carried from one time to another.
#[derive(Clone, Copy, Debug)]
pub struct ResponseCourse<'record, 'source, T: RealField, const N: usize> {
    pub(super) models: &'record [DirectCellKill<'record, 'source, T>; N],
    pub(super) exposure: &'record ExposureCourse<'record, 'source, T, N>,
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

    pub(super) fn match_fits(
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
