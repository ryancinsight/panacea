//! The ordered stage that admits scenario paths under one policy.
use super::super::{DeclineError, MaximumDecline, ResponseScenarios, Scan};
use core::num::NonZeroUsize;
use eunomia::RealField;
use moirai_iter::stream::{Stage, StageError};

/// One ordered stage with a compile-time policy and a nonzero path limit.
#[derive(Debug, Clone, Copy)]
pub struct Staged<'r, 's, T: RealField, const N: usize, P> {
    pub(super) set: ResponseScenarios<'r, 's, T, N>,
    pub(super) capacity: NonZeroUsize,
    pub(super) policy: P,
}

/// Domain errors preserve the original scenario and sample. Scheduling
/// failures are reported separately as [StageError::Executor].
pub type DeclineResult<'s, T> = Result<MaximumDecline<'s, T>, StageError<DeclineError<'s, T>>>;

impl<'r, 's, T: RealField, const N: usize> ResponseScenarios<'r, 's, T, N> {
    /// Select [Inline](super::Inline), [Scoped](super::Scoped) with
    /// [SyncTask](super::SyncTask), [Local](super::Local) or [Scheduled](super::Scheduled).
    /// At most capacity paths can be running or awaiting delivery.
    /// The inline strategy consumes one path at a time.
    #[inline]
    pub const fn staged<P>(self, policy: P, capacity: NonZeroUsize) -> Staged<'r, 's, T, N, P> {
        Staged {
            set: self,
            capacity,
            policy,
        }
    }
}

impl<'s, T: RealField, const N: usize, P> Staged<'_, 's, T, N, P> {
    #[inline]
    pub(super) fn stage(&self) -> Stage<true> {
        // The set is nonempty. A wider limit cannot admit another path.
        let paths = NonZeroUsize::new(self.set.rows.len()).expect("validated scenario set");
        Stage::ordered(self.capacity.min(paths))
    }

    /// Validate once before slicing the clock or admitting any work.
    #[inline]
    pub(super) fn validate(
        &self,
        first: usize,
        last: usize,
    ) -> Result<Scan<'s, T>, StageError<DeclineError<'s, T>>> {
        Scan::new(self.set.rows[0].course.offsets.len(), first, last).map_err(StageError::Item)
    }
}
