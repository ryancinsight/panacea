//! Unbound brain exposure with reversible passive transfer and competitive efflux.
//!
//! The Horae state appends brain amount in mol and unbound brain AUC in
//! mol·s/m³ to the four oral exposure coordinates. See the
//! [reference model](https://github.com/ryancinsight/panacea/blob/main/docs/brain-exposure-reference.md)
//! for the balance, units and limiting cases.

mod barrier;
mod model;
mod system;

pub use crate::transport::MolarAmountRate;
pub use barrier::{BrainBarrier, CompetitiveEfflux};

pub use model::{BrainExposure, BrainExposureError, BrainExposureState, STATE_LEN};
