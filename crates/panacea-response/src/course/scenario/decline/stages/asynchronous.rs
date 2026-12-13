//! A submitted future owns its validated numerical parameters. Only the
//! caller resolves borrowed identifiers and evidence from ordered results.
use super::super::super::{ScenarioSampleError, envelope::bounded_sample};
use super::super::{DeclineError, Prefix, Scan, Summary};
use super::{DeclineResult, Local, Scheduled, StageError, Staged};
use crate::{SampleError, direct::Curve};
use aequitas::systems::si::quantities::Time;
use alloc::sync::Arc;
use core::{future::Future, num::NonZeroUsize};
use eunomia::RealField;
use futures_util::{Stream, StreamExt, stream};
use panacea_core::pk::OneCompartment;

type PathResult<T> = Result<Summary<T>, StageError<SampleError<T>>>;

/// Each full budget yields inside the path. No task needs to retain an
/// observation history or borrow the caller's assay, tracer or scenario ID.
#[inline]
async fn evaluate<T: RealField, const N: usize>(
    models: [Curve<T>; N],
    kinetics: [OneCompartment<T>; N],
    first: usize,
    start: Time<T>,
    remaining: impl AsRef<[Time<T>]>,
    budget: NonZeroUsize,
) -> Result<Summary<T>, SampleError<T>> {
    let samples = core::iter::once(start)
        .chain(remaining.as_ref().iter().copied())
        .enumerate();
    let push = async move |state: &mut Option<Prefix<T, N>>,
                           (relative, elapsed): (usize, Time<T>)| {
        let index = first + relative;
        let (values, effect) = bounded_sample(index, elapsed, |i| kinetics[i], |i| models[i])?;
        Prefix::observe(state, index, values, effect);
        Ok::<_, SampleError<T>>(())
    };
    let peak = moirai_stream::try_fold_async(stream::iter(samples), None, budget, push).await?;
    Ok(peak.expect("validated window").summary())
}

impl<'s, T: RealField, const N: usize, P> Staged<'_, 's, T, N, P> {
    // The stream borrows the validated set. Its items capture only numerical
    // inputs and the clock storage, so the same code also produces owned jobs.
    #[inline]
    fn tasks<C: AsRef<[Time<T>]> + Clone + Send + Sync>(
        &self,
        first: usize,
        tail: C,
        budget: NonZeroUsize,
    ) -> impl Stream<
        Item = impl Future<Output = Result<Summary<T>, SampleError<T>>> + Send + use<T, N, P, C>,
    > {
        let models = self.set.models.each_ref().map(|m| m.curve());
        stream::iter(self.set.rows).map(move |path| {
            evaluate(
                models,
                path.course.tracers.each_ref().map(|t| *t.model),
                first,
                path.course.offsets[first],
                tail.clone(),
                budget,
            )
        })
    }

    #[inline]
    async fn combine(
        &self,
        mut scan: Scan<'s, T>,
        results: impl Stream<Item = PathResult<T>>,
    ) -> DeclineResult<'s, T> {
        // Only input-order delivery permits this indexed join to the
        // original, borrowed row. No identity field is synthesized.
        let mut ordered = core::pin::pin!(results.enumerate());
        while let Some((index, item)) = ordered.next().await {
            let path = &self.set.rows[index];
            let times = path.course.offsets;
            let summary = item.map_err(|error| match error {
                StageError::Item(source) => {
                    StageError::Item(DeclineError::Sample(ScenarioSampleError {
                        id: path.id,
                        source,
                    }))
                }
                StageError::Executor(e) => StageError::Executor(e),
            })?;
            scan.include(summary.bind(scan.window, path.id, times));
        }
        Ok(scan.finish())
    }
}

impl<'s, T: RealField, const N: usize> Staged<'_, 's, T, N, Local> {
    /// Poll bounded path futures on the caller. The sample budget applies
    /// to each path independently. Use the cooperative view for a global budget.
    ///
    /// # Errors
    /// Preserves window validation and the first path-major failure.
    #[inline]
    pub async fn maximum_decline(
        self,
        first: usize,
        last: usize,
        budget: NonZeroUsize,
    ) -> DeclineResult<'s, T> {
        let scan = self.validate(first, last)?;
        let tail = &self.set.rows[0].course.offsets[first + 1..=last];
        let tasks = self.tasks(first, tail, budget);
        let results = self
            .stage()
            .with(self.policy)
            .try_map(tasks, core::convert::identity);
        self.combine(scan, results).await
    }
}

impl<'s, T: RealField, const N: usize> Staged<'_, 's, T, N, Scheduled> {
    /// Dispatch to Moirai workers. Copy the requested clock tail once and
    /// share it across admitted paths. Each worker yields after each full
    /// sample budget. Drop requests cancellation at a poll boundary.
    ///
    /// # Errors
    /// Reports invalid windows, the first path-major sample failure, or an
    /// executor error. Outstanding siblings may finish their current poll.
    #[inline]
    pub async fn maximum_decline(
        self,
        first: usize,
        last: usize,
        budget: NonZeroUsize,
    ) -> DeclineResult<'s, T> {
        let scan = self.validate(first, last)?;
        // Strictly increasing nonnegative clocks can only disagree in
        // zero's sign at index 0. Keep the first selected offset per row.
        let tail: Arc<[Time<T>]> = Arc::from(&self.set.rows[0].course.offsets[first + 1..=last]);
        let tasks = self.tasks(first, tail, budget);
        let results = self
            .stage()
            .with(self.policy)
            .try_map(tasks, core::convert::identity);
        self.combine(scan, results).await
    }
}
