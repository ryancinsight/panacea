//! Maximum decline over strictly ordered scheduled pairs in one named path.
use super::{ResponseScenarios, ScenarioSampleError, ScenarioTrajectory};
use crate::interval::{Effects, down};
use aequitas::systems::si::quantities::{Dimensionless, MolarConcentration, Time};
use core::num::NonZeroUsize;
use eunomia::RealField;
use moirai_stream::Fold;

#[cfg(feature = "stages")]
pub mod stages;

/// Maximum nonnegative drop in the predicted fraction killed.
/// The witness attains the native result. Other pairs or scenarios
/// can supply the outward bounds on the maximum.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaximumDecline<'s, T: RealField> {
    /// Inclusive schedule indices requested.
    pub window: [usize; 2],
    pub scenario_id: &'s str,
    /// Earlier and later sample indices in the original schedule.
    pub indices: [usize; 2],
    /// Corresponding elapsed durations from the common input.
    pub offsets: [Time<T>; 2],
    pub decline: Dimensionless<T>,
    pub lower: Dimensionless<T>,
    pub upper: Dimensionless<T>,
}

/// First bad index, invalid ordering or failed in-window sample.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DeclineError<'s, T: RealField> {
    Index { index: usize, len: usize },
    InvalidWindow { first: usize, last: usize },
    Sample(ScenarioSampleError<'s, T>),
}

/// Largest preceding upper endpoint, and the largest from any
/// concentration vector distinct from the leader's. Equal vectors
/// at fixed fits have identical effects and exact zero paired change.
struct UpperPeak<T: RealField, const N: usize> {
    vector: [MolarConcentration<T>; N],
    upper: T,
    other: T,
}

impl<T: RealField, const N: usize> UpperPeak<T, N> {
    /// Query before inserting the destination, so a sample can never
    /// supply both ends of its own drop. Negated downward subtraction
    /// rounds upward, even when the subtraction crosses a binade.
    #[inline]
    fn advance(&mut self, vector: [MolarConcentration<T>; N], effect: Effects<T>) -> T {
        if vector == self.vector {
            // Clamp before negation to keep a repeated zero control
            // at positive zero, even when max ties select the right operand.
            return if self.other <= effect.lower {
                T::ZERO
            } else {
                -down(effect.lower, self.other)
            };
        }
        let prior = self.upper;
        if effect.upper > prior {
            self.vector = vector;
            self.upper = effect.upper;
            self.other = prior;
        } else {
            self.other = self.other.max(effect.upper);
        }
        -down(effect.lower, prior)
    }
}

/// One prefix per path. The first pair witnesses a zero maximum.
struct Prefix<T: RealField, const N: usize> {
    upper_peak: UpperPeak<T, N>,
    lower_peak: T,
    peak: T,
    origin: usize,
    indices: [usize; 2],
    decline: T,
    lower: T,
    upper: T,
}

impl<T: RealField, const N: usize> Prefix<T, N> {
    #[inline]
    fn observe(
        state: &mut Option<Self>,
        i: usize,
        values: [MolarConcentration<T>; N],
        current: Effects<T>,
    ) {
        if let Some(prefix) = state {
            prefix.advance(i, values, current);
        } else {
            *state = Some(Self::new(i, values, current));
        }
    }

    #[inline]
    fn new(first: usize, vector: [MolarConcentration<T>; N], start: Effects<T>) -> Self {
        Self {
            // Zero is neutral when no distinct vector exists. Subtracting
            // a nonnegative lower endpoint cannot raise the upper maximum.
            upper_peak: UpperPeak {
                vector,
                upper: start.upper,
                other: T::ZERO,
            },
            lower_peak: start.lower,
            peak: start.corners[0],
            origin: first,
            indices: [first, first + 1],
            decline: T::ZERO,
            lower: T::ZERO,
            upper: T::ZERO,
        }
    }

    /// Each directed difference is monotone in the origin for a fixed
    /// destination. Only the upper maximum needs equal-vector exclusion.
    #[inline]
    fn advance(&mut self, j: usize, values: [MolarConcentration<T>; N], current: Effects<T>) {
        let native = current.corners[0];
        let candidate = self.peak - native;
        if candidate > self.decline {
            self.decline = candidate;
            self.indices = [self.origin, j];
        }
        self.lower = self.lower.max(down(self.lower_peak, current.upper));
        self.upper = self.upper.max(self.upper_peak.advance(values, current));
        if native > self.peak {
            self.peak = native;
            self.origin = j;
        }
        self.lower_peak = self.lower_peak.max(current.lower);
    }
}

/// A worker returns only a winning pair and the two independent extrema.
/// Resolve evidence and time bits on the caller using the originating row.
struct Summary<T> {
    indices: [usize; 2],
    decline: T,
    lower: T,
    upper: T,
}

impl<T: RealField, const N: usize> Prefix<T, N> {
    #[inline]
    fn summary(self) -> Summary<T> {
        Summary {
            indices: self.indices,
            decline: self.decline,
            lower: self.lower,
            upper: self.upper,
        }
    }
}

impl<T: RealField> Summary<T> {
    #[inline]
    fn bind<'s>(
        self,
        window: [usize; 2],
        scenario_id: &'s str,
        times: &[Time<T>],
    ) -> MaximumDecline<'s, T> {
        MaximumDecline {
            window,
            scenario_id,
            indices: self.indices,
            offsets: self.indices.map(|k| times[k]),
            decline: Dimensionless::from_base(self.decline),
            lower: Dimensionless::from_base(self.lower),
            upper: Dimensionless::from_base(self.upper),
        }
    }
}

struct Scan<'s, T: RealField, const N: usize> {
    window: [usize; 2],
    prefix: Option<Prefix<T, N>>,
    best: Option<MaximumDecline<'s, T>>,
}

impl<'s, T: RealField, const N: usize> Scan<'s, T, N> {
    #[inline]
    fn new(len: usize, first: usize, last: usize) -> Result<Self, DeclineError<'s, T>> {
        for index in [first, last] {
            if index >= len {
                return Err(DeclineError::Index { index, len });
            }
        }
        if first >= last {
            return Err(DeclineError::InvalidWindow { first, last });
        }
        Ok(Self::empty([first, last]))
    }

    #[inline]
    fn empty(window: [usize; 2]) -> Self {
        Self {
            window,
            prefix: None,
            best: None,
        }
    }

    #[inline]
    fn push(
        &mut self,
        (path, i): (ScenarioTrajectory<'_, 's, T, N>, usize),
    ) -> Result<(), DeclineError<'s, T>> {
        let times = path.scenario.course.times;
        let (values, current) = path.bounded(i, times[i]).map_err(DeclineError::Sample)?;
        Prefix::observe(&mut self.prefix, i, values, current);
        if i == self.window[1] {
            let prefix = self.prefix.take().expect("observed path");
            self.include(prefix.summary().bind(self.window, path.scenario.id, times));
        }
        Ok(())
    }

    #[inline]
    fn include(&mut self, mut row: MaximumDecline<'s, T>) {
        if let Some(best) = self.best {
            // The winning path and the two extremal bounds may differ.
            let lower = if row.lower > best.lower {
                row.lower
            } else {
                best.lower
            };
            let upper = if row.upper > best.upper {
                row.upper
            } else {
                best.upper
            };
            if row.decline <= best.decline {
                row = best;
            }
            row.lower = lower;
            row.upper = upper;
        }
        self.best = Some(row);
        self.prefix = None;
    }

    #[inline]
    fn finish(self) -> MaximumDecline<'s, T> {
        self.best
            .expect("validated nonempty set and complete window")
    }
}

impl<'s, T: RealField, const N: usize> ScenarioTrajectory<'_, 's, T, N> {
    /// Largest earlier minus later response, clamped at zero, on this
    /// inclusive window. Ties prefer the earliest destination and then
    /// the earliest highest native peak strictly before that destination.
    /// The first pair witnesses zero. Bounds apply at represented inputs.
    ///
    /// # Errors
    /// Requires two ordered in-range indices and a resolved prediction
    /// at every selected offset.
    #[inline]
    pub fn maximum_decline(
        self,
        first: usize,
        last: usize,
    ) -> Result<MaximumDecline<'s, T>, DeclineError<'s, T>> {
        let state = Scan::new(self.scenario.course.times.len(), first, last)?;
        self.reduce(state)
    }

    #[inline]
    fn reduce(self, state: Scan<'s, T, N>) -> Result<MaximumDecline<'s, T>, DeclineError<'s, T>> {
        let [first, last] = state.window;
        let items = (first..=last).map(|i| (self, i));
        Ok(Fold::new(state, Scan::push).run(items)?.finish())
    }
}

/// Borrowed scenario view with a per-poll sample budget.
#[derive(Clone, Copy, Debug)]
pub struct CooperativeScenarios<'r, 's, T: RealField, const N: usize> {
    set: ResponseScenarios<'r, 's, T, N>,
    budget: NonZeroUsize,
}

impl<'r, 's, T: RealField, const N: usize> ResponseScenarios<'r, 's, T, N> {
    /// Yield after each budget of successful samples across all paths.
    #[inline]
    pub const fn cooperative(self, budget: NonZeroUsize) -> CooperativeScenarios<'r, 's, T, N> {
        CooperativeScenarios { set: self, budget }
    }

    // Scenario validation establishes a common schedule and nonempty set.
    #[inline]
    fn window(
        self,
        first: usize,
        last: usize,
    ) -> impl Iterator<Item = (ScenarioTrajectory<'r, 's, T, N>, usize)> {
        self.trajectories()
            .flat_map(move |path| (first..=last).map(move |i| (path, i)))
    }

    /// Bound the maximum decline over complete named paths. The first
    /// scenario wins a native tie. Within each scenario the ordering
    /// follows [the trajectory query](ScenarioTrajectory::maximum_decline).
    /// Each selected offset is evaluated once per path without a history.
    ///
    /// # Errors
    /// Rejects invalid windows or any failed in-window prediction.
    #[inline]
    pub fn maximum_decline(
        self,
        first: usize,
        last: usize,
    ) -> Result<MaximumDecline<'s, T>, DeclineError<'s, T>> {
        let state = Scan::new(self.rows[0].course.times.len(), first, last)?;
        Ok(Fold::new(state, Scan::push)
            .run(self.window(first, last))?
            .finish())
    }
}

impl<'s, T: RealField, const N: usize> CooperativeScenarios<'_, 's, T, N> {
    /// Evaluate [ResponseScenarios::maximum_decline] in delivery order.
    /// Self-wakes and yields after each full sample budget, including an
    /// exact final multiple. Dropping the future discards all partial state.
    ///
    /// # Errors
    /// Preserves the direct query's validation and first failing sample.
    #[inline]
    pub async fn maximum_decline(
        self,
        first: usize,
        last: usize,
    ) -> Result<MaximumDecline<'s, T>, DeclineError<'s, T>> {
        let state = Scan::new(self.set.rows[0].course.times.len(), first, last)?;
        let stream = futures_util::stream::iter(self.set.window(first, last));
        Ok(Fold::new(state, Scan::push)
            .consume(stream, self.budget)
            .await?
            .finish())
    }
}
