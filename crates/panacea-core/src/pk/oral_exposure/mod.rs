//! First-order depot absorption and unbound plasma exposure for an abstract tracer.
//!
//! The Horae state contains depot, plasma and eliminated amounts in mol,
//! followed by cumulative unbound exposure in mol·s/m³. Each amount rate
//! is an internal flux posted once to a debit and once to a credit.

mod model;
mod system;

pub(super) const REMOVAL_COORDINATE: usize = 2;

pub use model::{
    MolarExposure, OralExposure, OralExposureError, OralExposureState, OralRates, STATE_LEN,
};
