//! Account for a single primary metabolite of an abstract parent tracer.
//!
//! Keep the six parent brain-exposure coordinates, including cumulative
//! total parent removal. Append metabolite amount, eliminated metabolite
//! amount, and unbound metabolite concentration-time exposure.
//! See the [reference](https://github.com/ryancinsight/panacea/blob/main/docs/metabolite-accounting-reference.md)
//! for the molar tracer balance and limits.

mod model;
mod system;

pub use model::{MetaboliteAccounting, MetaboliteError, MetaboliteState, STATE_LEN};
