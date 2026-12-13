//! The two iterator policies differ only in admission and placement.
use super::{DeclineResult, Inline, Scan, Scoped, Staged, SyncTask};
use eunomia::RealField;
use moirai_stream::Fold;

#[inline]
fn combine<'s, T: RealField, const N: usize>(
    scan: Scan<'s, T, N>,
    rows: impl Iterator<Item = DeclineResult<'s, T>>,
) -> DeclineResult<'s, T> {
    let reduce = |scan: &mut Scan<'s, T, N>, row: DeclineResult<'s, T>| {
        scan.include(row?);
        Ok(())
    };
    Fold::new(scan, reduce).run(rows).map(Scan::finish)
}

impl<'s, T: RealField, const N: usize> Staged<'_, 's, T, N, Inline> {
    /// Compute independent paths on the caller with no scheduler or allocation.
    ///
    /// # Errors
    /// Returns the first invalid index, window or failed sample.
    #[inline]
    pub fn maximum_decline(self, first: usize, last: usize) -> DeclineResult<'s, T> {
        let scan = self.validate(first, last)?;
        let window = scan.window;
        let rows = self
            .stage()
            .with(self.policy)
            .try_map(self.set.trajectories(), |path| {
                path.reduce(Scan::empty(window))
            });
        combine(scan, rows)
    }
}

impl<'s, T: RealField, const N: usize> Staged<'_, 's, T, N, Scoped<SyncTask>> {
    /// Borrow the original models and clocks in joined compute jobs.
    ///
    /// # Errors
    /// Returns the first ordered domain error or an admission failure.
    #[inline]
    pub fn maximum_decline(self, first: usize, last: usize) -> DeclineResult<'s, T> {
        let scan = self.validate(first, last)?;
        let window = scan.window;
        let rows = self
            .stage()
            .with(self.policy)
            .try_map(self.set.trajectories(), |path| {
                path.reduce(Scan::empty(window))
            });
        combine(scan, rows)
    }
}
