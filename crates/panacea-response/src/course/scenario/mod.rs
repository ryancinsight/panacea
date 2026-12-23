//! One response path per named, complete joint exposure scenario.
mod change;
mod decline;
mod envelope;
mod set;
mod threshold;
pub use change::{PairedChange, PairedChangeError};
pub use decline::{CooperativeScenarios, DeclineError, MaximumDecline};
pub use envelope::{ScenarioEnvelope, ScenarioRange};
pub use set::{
    ResponseScenarios, ScenarioPoint, ScenarioResponseError, ScenarioSampleError,
    ScenarioTrajectory,
};
pub use threshold::{ThresholdError, ThresholdRun};

#[cfg(feature = "stages")]
pub use decline::stages;
