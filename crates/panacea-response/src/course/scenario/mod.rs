//! One response path per named, complete joint exposure scenario.
mod change;
mod decline;
pub use change::{PairedChange, PairedChangeError};
pub use decline::{CooperativeScenarios, DeclineError, MaximumDecline};
mod envelope;
pub use envelope::{ScenarioEnvelope, ScenarioRange};

use eunomia::RealField;
use panacea_core::pd::{ExposureScenario, ScenarioSetError};

use super::{ResponseCourse, ResponseCourseError, ResponseSample, SampleError};
use crate::DirectCellKill;

/// Validation failed before any partial trajectory was returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScenarioResponseError {
    Set(ScenarioSetError),
    Fit(ResponseCourseError),
}

/// A numerical failure retains the scenario, time and agent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScenarioSampleError<'source, T: RealField> {
    pub id: &'source str,
    pub source: SampleError<T>,
}

/// Validated finite alternatives, sharing a single set of fixed fits.
#[derive(Clone, Copy, Debug)]
pub struct ResponseScenarios<'r, 's, T: RealField, const N: usize> {
    models: &'r [DirectCellKill<'r, 's, T>; N],
    rows: &'r [ExposureScenario<'r, 's, T, N>],
}

/// A path whose tracer models cannot change at a crossing.
#[derive(Clone, Copy, Debug)]
pub struct ScenarioTrajectory<'r, 's, T: RealField, const N: usize> {
    scenario: &'r ExposureScenario<'r, 's, T, N>,
    course: ResponseCourse<'r, 's, T, N>,
}

/// One labeled prediction with the complete original scenario evidence.
#[derive(Clone, Copy, Debug)]
pub struct ScenarioPoint<'r, 's, T: RealField, const N: usize> {
    pub scenario: &'r ExposureScenario<'r, 's, T, N>,
    pub sample: ResponseSample<'r, 's, T, N>,
}

impl<'r, 's, T: RealField, const N: usize> ResponseScenarios<'r, 's, T, N> {
    /// Bind fixed assay fits to every declared joint alternative.
    /// All elapsed offsets must refer to the same input event.
    ///
    /// # Errors
    /// Rejects an invalid set or a mismatch with the ordered assay fits.
    pub fn new(
        models: &'r [DirectCellKill<'r, 's, T>; N],
        rows: &'r [ExposureScenario<'r, 's, T, N>],
    ) -> Result<Self, ScenarioResponseError> {
        ExposureScenario::validate_set(rows).map_err(ScenarioResponseError::Set)?;
        // Matching every row to the reference is transitive, including
        // the source namespace of each non-registry label.
        ResponseCourse::match_fits(models, &rows[0].course).map_err(ScenarioResponseError::Fit)?;
        Ok(Self { models, rows })
    }

    /// Iterate complete alternatives in declaration order. Compute any
    /// multi-time statistic within a path before comparing alternatives.
    #[inline]
    pub fn trajectories(
        self,
    ) -> impl DoubleEndedIterator<Item = ScenarioTrajectory<'r, 's, T, N>> + ExactSizeIterator {
        self.rows.iter().map(move |scenario| ScenarioTrajectory {
            scenario,
            course: ResponseCourse {
                models: self.models,
                exposure: &scenario.course,
            },
        })
    }
}

impl<'r, 's, T: RealField, const N: usize> ScenarioTrajectory<'r, 's, T, N> {
    /// Original joint PK evidence for this entire path.
    pub const fn scenario(&self) -> &'r ExposureScenario<'r, 's, T, N> {
        self.scenario
    }

    /// Evaluate on demand with the same scenario for every offset.
    #[inline]
    pub fn samples(
        self,
    ) -> impl DoubleEndedIterator<
        Item = Result<ScenarioPoint<'r, 's, T, N>, ScenarioSampleError<'s, T>>,
    > + ExactSizeIterator {
        let scenario = self.scenario;
        self.course.samples().map(move |result| {
            result
                .map(|sample| ScenarioPoint { scenario, sample })
                .map_err(|source| ScenarioSampleError {
                    id: scenario.id,
                    source,
                })
        })
    }
}

#[cfg(feature = "stages")]
pub use decline::stages;
