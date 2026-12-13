//! One response path per named, complete joint exposure scenario.
mod change;
mod decline;
mod envelope;
mod set;
pub use change::{PairedChange, PairedChangeError};
pub use decline::{CooperativeScenarios, DeclineError, MaximumDecline};
pub use envelope::{ScenarioEnvelope, ScenarioRange};
pub use set::{
    ResponseScenarios, ScenarioPoint, ScenarioResponseError, ScenarioSampleError,
    ScenarioTrajectory,
};

#[cfg(feature = "stages")]
pub use decline::stages;
