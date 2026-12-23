//! Longest consecutive run of scheduled readouts at or above a threshold.
use super::{ResponseScenarios, ScenarioSampleError, ScenarioTrajectory};
use crate::interval::Effects;
use aequitas::systems::si::quantities::{Dimensionless, Time};
use eunomia::RealField;
use moirai_stream::Fold;

/// Longest consecutive run of scheduled readouts with response at or above
/// the declared threshold inside an inclusive window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThresholdRun<'s, T: RealField> {
    /// Inclusive schedule indices requested.
    pub window: [usize; 2],
    /// Declared finite threshold fraction in `[0, 1]`.
    pub threshold: Dimensionless<T>,
    /// First scenario attaining the longest native run.
    pub scenario_id: &'s str,
    /// Longest native consecutive run length (`0` if no readout meets threshold).
    pub len: usize,
    /// Inclusive schedule indices of the first longest native run.
    pub indices: Option<[usize; 2]>,
    /// Corresponding elapsed durations from the common schedule.
    pub offsets: Option<[Time<T>; 2]>,
    /// Longest guaranteed consecutive run (`lower >= threshold`).
    pub lower_len: usize,
    /// Longest possible consecutive run (`upper >= threshold`).
    pub upper_len: usize,
}

/// Validation failure or failed in-window sample.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ThresholdError<'s, T: RealField> {
    /// Threshold must be finite and within `[0, 1]`.
    InvalidThreshold(Dimensionless<T>),
    /// A window endpoint lies outside the shared schedule.
    Index {
        /// First window endpoint out of range.
        index: usize,
        /// Number of scheduled times.
        len: usize,
    },
    /// The window endpoints are out of order (`first > last`).
    InvalidWindow {
        /// Requested first index.
        first: usize,
        /// Requested last index.
        last: usize,
    },
    /// A sample inside the window failed on some scenario.
    Sample(ScenarioSampleError<'s, T>),
}

#[derive(Clone, Copy, Debug, Default)]
struct RunTracker {
    cur: usize,
    cur_start: usize,
    best: usize,
    best_indices: Option<[usize; 2]>,
}

impl RunTracker {
    #[inline]
    fn push(&mut self, index: usize, hit: bool) {
        if hit {
            if self.cur == 0 {
                self.cur_start = index;
            }
            self.cur += 1;
            if self.cur > self.best {
                self.best = self.cur;
                self.best_indices = Some([self.cur_start, index]);
            }
        } else {
            self.cur = 0;
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct PathState {
    native: RunTracker,
    lower: RunTracker,
    upper: RunTracker,
}

impl PathState {
    #[inline]
    fn observe<T: RealField>(&mut self, index: usize, effect: Effects<T>, threshold: T) {
        self.native.push(index, effect.corners[0] >= threshold);
        self.lower.push(index, effect.lower >= threshold);
        self.upper.push(index, effect.upper >= threshold);
    }

    #[inline]
    fn bind<'s, T: RealField>(
        self,
        window: [usize; 2],
        threshold: Dimensionless<T>,
        scenario_id: &'s str,
        times: &[Time<T>],
    ) -> ThresholdRun<'s, T> {
        ThresholdRun {
            window,
            threshold,
            scenario_id,
            len: self.native.best,
            indices: self.native.best_indices,
            offsets: self.native.best_indices.map(|pair| pair.map(|k| times[k])),
            lower_len: self.lower.best,
            upper_len: self.upper.best,
        }
    }
}

struct Scan<'s, T: RealField> {
    window: [usize; 2],
    threshold: Dimensionless<T>,
    best: Option<ThresholdRun<'s, T>>,
}

impl<'s, T: RealField> Scan<'s, T> {
    #[inline]
    fn new(
        len: usize,
        first: usize,
        last: usize,
        threshold: Dimensionless<T>,
    ) -> Result<Self, ThresholdError<'s, T>> {
        let value = *threshold.as_base();
        if !value.is_finite() || value < T::ZERO || value > T::ONE {
            return Err(ThresholdError::InvalidThreshold(threshold));
        }
        for index in [first, last] {
            if index >= len {
                return Err(ThresholdError::Index { index, len });
            }
        }
        if first > last {
            return Err(ThresholdError::InvalidWindow { first, last });
        }
        Ok(Self {
            window: [first, last],
            threshold,
            best: None,
        })
    }

    #[inline]
    fn include(&mut self, mut row: ThresholdRun<'s, T>) {
        if let Some(best) = self.best {
            let lower_len = row.lower_len.max(best.lower_len);
            let upper_len = row.upper_len.max(best.upper_len);
            if row.len <= best.len {
                row = best;
            }
            row.lower_len = lower_len;
            row.upper_len = upper_len;
        }
        self.best = Some(row);
    }

    #[inline]
    fn finish(self) -> ThresholdRun<'s, T> {
        self.best
            .expect("validated nonempty set and complete window")
    }
}

impl<'s, T: RealField, const N: usize> ScenarioTrajectory<'_, 's, T, N> {
    /// Bound the longest consecutive run of scheduled readouts at or above
    /// `threshold` within this inclusive window.
    ///
    /// # Errors
    /// Rejects thresholds outside `[0, 1]`, out-of-range or reversed window
    /// endpoints, and any failed in-window prediction.
    #[inline]
    pub fn longest_run_at_or_above(
        self,
        first: usize,
        last: usize,
        threshold: Dimensionless<T>,
    ) -> Result<ThresholdRun<'s, T>, ThresholdError<'s, T>> {
        let scan = Scan::new(self.scenario.course.offsets.len(), first, last, threshold)?;
        self.reduce_threshold_run(scan.window, scan.threshold)
    }

    #[inline]
    fn reduce_threshold_run(
        self,
        window: [usize; 2],
        threshold: Dimensionless<T>,
    ) -> Result<ThresholdRun<'s, T>, ThresholdError<'s, T>> {
        let [first, last] = window;
        let times = self.scenario.course.offsets;
        let limit = *threshold.as_base();
        let samples = times[first..=last].iter().copied().enumerate();
        let push = |state: &mut PathState, (relative, elapsed)| {
            let i = first + relative;
            let (_, effect) = self.bounded(i, elapsed).map_err(ThresholdError::Sample)?;
            state.observe(i, effect, limit);
            Ok::<_, ThresholdError<'s, T>>(())
        };
        let state = Fold::new(PathState::default(), push).run(samples)?;
        Ok(state.bind(window, threshold, self.scenario.id, times))
    }
}

impl<'s, T: RealField, const N: usize> ResponseScenarios<'_, 's, T, N> {
    /// Bound the longest consecutive run of scheduled readouts at or above
    /// `threshold` over complete named paths.
    ///
    /// Ties keep the earliest run within a scenario and the first scenario
    /// across the set. `lower_len` and `upper_len` aggregate independently.
    ///
    /// # Errors
    /// Rejects thresholds outside `[0, 1]`, out-of-range or reversed window
    /// endpoints, and any failed in-window prediction.
    #[inline]
    pub fn longest_run_at_or_above(
        self,
        first: usize,
        last: usize,
        threshold: Dimensionless<T>,
    ) -> Result<ThresholdRun<'s, T>, ThresholdError<'s, T>> {
        let mut scan = Scan::new(self.rows[0].course.offsets.len(), first, last, threshold)?;
        for path in self.trajectories() {
            scan.include(path.reduce_threshold_run(scan.window, scan.threshold)?);
        }
        Ok(scan.finish())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run_tracker_handles_splits_ties_and_trailing_runs() {
        // Equal-length split runs: [1, 2] and [4, 5] -> keep earliest [1, 2].
        let mut tracker = RunTracker::default();
        for (i, hit) in [false, true, true, false, true, true, false]
            .into_iter()
            .enumerate()
        {
            tracker.push(i, hit);
        }
        assert_eq!(tracker.best, 2);
        assert_eq!(tracker.best_indices, Some([1, 2]));

        // Strictly longer trailing run: [0] then [2, 4].
        let mut trailing = RunTracker::default();
        for (i, hit) in [true, false, true, true, true].into_iter().enumerate() {
            trailing.push(i, hit);
        }
        assert_eq!(trailing.best, 3);
        assert_eq!(trailing.best_indices, Some([2, 4]));

        // All misses stay empty.
        let mut empty = RunTracker::default();
        for i in 0..4 {
            empty.push(i, false);
        }
        assert_eq!(empty.best, 0);
        assert_eq!(empty.best_indices, None);
    }
}
