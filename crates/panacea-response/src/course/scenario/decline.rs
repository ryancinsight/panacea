//! Maximum decline over strictly ordered scheduled pairs in one named path.
use super::{ResponseScenarios, ScenarioSampleError, ScenarioTrajectory};
use crate::interval::{Effects, down};
use aequitas::systems::si::quantities::{Dimensionless, MolarConcentration, Time};
use eunomia::RealField;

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
    other: Option<T>,
}

impl<T: RealField, const N: usize> UpperPeak<T, N> {
    /// Query before inserting the destination, so a sample can never
    /// supply both ends of its own drop. Negated downward subtraction
    /// rounds upward, even when the subtraction crosses a binade.
    #[inline]
    fn advance(&mut self, vector: [MolarConcentration<T>; N], effect: Effects<T>) -> T {
        if vector == self.vector {
            return self.other.map_or(T::ZERO, |u| -down(effect.lower, u));
        }
        let prior = self.upper;
        if effect.upper > prior {
            self.vector = vector;
            self.upper = effect.upper;
            self.other = Some(prior);
        } else {
            self.other = Some(self.other.map_or(effect.upper, |u| u.max(effect.upper)));
        }
        -down(effect.lower, prior)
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
        let times = self.scenario.course.times;
        for index in [first, last] {
            if index >= times.len() {
                return Err(DeclineError::Index {
                    index,
                    len: times.len(),
                });
            }
        }
        if first >= last {
            return Err(DeclineError::InvalidWindow { first, last });
        }
        let sample = |i| self.bounded(i, times[i]).map_err(DeclineError::Sample);
        let (vector, start) = sample(first)?;
        let mut upper_peak = UpperPeak {
            vector,
            upper: start.upper,
            other: None,
        };
        let mut lower_peak = start.lower;
        let mut peak = start.corners[0];
        let mut origin = first;
        let mut indices = [first, first + 1];
        let (mut decline, mut lower, mut upper) = (T::ZERO, T::ZERO, T::ZERO);
        // For a fixed destination each directed difference is monotone
        // in its origin. Equal inputs contribute at most zero to the
        // lower and native maxima. Only the upper needs exclusion.
        for j in first + 1..=last {
            let (values, current) = sample(j)?;
            let native = current.corners[0];
            let candidate = peak - native;
            if candidate > decline {
                decline = candidate;
                indices = [origin, j];
            }
            lower = lower.max(down(lower_peak, current.upper));
            upper = upper.max(upper_peak.advance(values, current));
            if native > peak {
                peak = native;
                origin = j;
            }
            lower_peak = lower_peak.max(current.lower);
        }
        Ok(MaximumDecline {
            window: [first, last],
            scenario_id: self.scenario.id,
            indices,
            offsets: indices.map(|i| times[i]),
            decline: Dimensionless::from_base(decline),
            lower: Dimensionless::from_base(lower),
            upper: Dimensionless::from_base(upper),
        })
    }
}

impl<'s, T: RealField, const N: usize> ResponseScenarios<'_, 's, T, N> {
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
        let mut paths = self.trajectories();
        let mut best = paths
            .next()
            .expect("validated nonempty scenario set")
            .maximum_decline(first, last)?;
        for path in paths {
            let row = path.maximum_decline(first, last)?;
            // max over paths of the lower bounds is a lower bound on
            // the global maximum, independently of which path wins.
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
            if row.decline > best.decline {
                best = row;
            }
            best.lower = lower;
            best.upper = upper;
        }
        Ok(best)
    }
}
