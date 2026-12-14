//! Matched fixed-fit Bliss responses on an explicit feasible set.
mod bliss;
mod composition;
mod panel;
pub(crate) use bliss::evaluate_region;
pub use bliss::{BlissInterval, CombinationError};
pub(crate) use composition::union;
pub use panel::{PanelError, expected_kill};
