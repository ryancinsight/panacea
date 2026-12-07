//! Well-mixed, constant-volume compartments with explicit solute clearance.
//!
//! All compartments use the same caller-defined positional species order.
//! Each concentration and derivative slice is compartment-major. The
//! Horae system seam uses base SI molar concentration and reaction rate.
//! An owning provider such as Prometheus supplies each local reaction network.
//!
//! ```
//! use aequitas::systems::si::quantities::{Time, Volume, VolumetricFlowRate};
//! use horae::{system::ExplicitSystem, time::Instant};
//! use panacea_core::pk::compartment::{Compartment, CompartmentIndex, CompartmentSystem, SoluteTransfer};
//! let compartments = [Compartment { volume: Volume::from_base(2.0), reactions: None }];
//! let flow = [SoluteTransfer { source: CompartmentIndex::new(0).unwrap(),
//!     destination: None, species: 0, clearance: VolumetricFlowRate::from_base(1.0) }];
//! let model = CompartmentSystem::<f64>::new(1, &compartments, &flow).unwrap();
//! let time = Instant::new(Time::from_base(0.0)).unwrap();
//! let mut derivative = [0.0];
//! model.evaluate(time, &[4.0], &mut derivative).unwrap();
//! assert_eq!(derivative, [-2.0]);
//! ```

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
