//! Ordered maximum-decline policies. Work may overlap across independent
//! scenarios. Within a path, the prefix always advances in sample order.
//!
//! Use `set.staged(Scoped(SyncTask), capacity).maximum_decline(first, last)`
//! for borrowed worker jobs or `set.staged(Scheduled, capacity)
//! .maximum_decline(first, last, budget).await` for owned worker futures.
//! The ordinary methods retain their portable, allocation-free contract.
mod asynchronous;
mod staged;
mod synchronous;

pub use moirai_iter::{
    pipeline::SyncTask,
    stream::{Inline, Local, Scheduled, Scoped, StageError},
};
pub use staged::{DeclineResult, Staged};
