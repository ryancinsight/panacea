//! Direct response models over qualified Panacea assay fits.
#![no_std]
#![forbid(unsafe_code)]
#![deny(missing_docs)]

#[cfg(feature = "stages")]
extern crate alloc;

mod direct;
pub use direct::{DirectCellKill, DirectError};

mod interval;
pub use interval::{IntervalChange, IntervalChangeError, IntervalError, ResponseInterval};

mod combination;
pub use combination::{BlissInterval, CombinationError, PanelError, expected_kill};

mod course;
pub use course::{
    CooperativeScenarios, DeclineError, MaximumDecline, PairedChange, PairedChangeError,
    ResponseCourse, ResponseCourseError, ResponseSample, ResponseScenarios, SampleError,
    SampleFailure, ScenarioEnvelope, ScenarioPoint, ScenarioRange, ScenarioResponseError,
    ScenarioSampleError, ScenarioTrajectory, ThresholdError, ThresholdRun,
};

#[cfg(test)]
#[path = "../../panacea-core/tests/common/trace.rs"]
mod trace;

#[cfg(feature = "stages")]
pub use course::stages;
