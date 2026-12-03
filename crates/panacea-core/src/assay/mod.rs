//! Borrowed assay evidence and validation over Aequitas quantities.

mod conditions;
mod context;
mod ph;

pub use conditions::{
    AssayConditions, AssayReagent, BindingSite, InhibitionMode, ProteinConformation,
};
pub use context::{AssayContext, AssayError, AssayMethod};
pub use ph::Ph;
