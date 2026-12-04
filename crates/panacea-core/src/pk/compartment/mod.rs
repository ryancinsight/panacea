//! Well-mixed, constant-volume compartments with explicit solute clearance.
//!
//! All compartments use the same caller-defined positional species order.
//! Each concentration and derivative slice is compartment-major. The
//! Horae system seam uses base SI molar concentration and reaction rate.
//! An owning provider such as Prometheus supplies each local reaction network.

mod balance;
mod error;
mod flow;
mod index;
mod model;
mod transport_only;

pub use error::{BalanceError, ConfigurationError};
pub use flow::SoluteTransfer;
pub use index::CompartmentIndex;
pub use model::{Compartment, CompartmentSystem};
pub use transport_only::TransportOnly;
