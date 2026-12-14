//! Between-offset comparisons within an immutable scenario.
use super::{ResponseScenarios, ScenarioRange, ScenarioSampleError, ScenarioTrajectory};
use aequitas::systems::si::quantities::{Dimensionless, Time};
use eunomia::RealField;

/// Signed change in predicted kill, destination minus origin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairedChange<'s, T: RealField> {
    /// Origin and destination schedule indices in subtraction order.
    pub indices: [usize; 2],
    /// Durations from the same input event in subtraction order.
    pub offsets: [Time<T>; 2],
    /// Native differences and the first scenario attaining each extreme.
    pub change: ScenarioRange<'s, Dimensionless<T>>,
    /// Outward lower bound on the change, conditional on represented
    /// concentrations.
    pub lower: Dimensionless<T>,
    /// Outward upper bound on the change, conditional on represented
    /// concentrations.
    pub upper: Dimensionless<T>,
}

/// Invalid schedule index or a failed path at a requested offset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PairedChangeError<'s, T: RealField> {
    /// A requested index lies outside the shared schedule.
    Index {
        /// First requested index out of range.
        index: usize,
        /// Number of scheduled times.
        len: usize,
    },
    /// A requested sample failed on some scenario.
    Sample(ScenarioSampleError<'s, T>),
}

impl<'s, T: RealField, const N: usize> ScenarioTrajectory<'_, 's, T, N> {
    /// Evaluate only the two requested readouts on this complete path.
    /// Identical represented inputs to fixed fits have exact zero change.
    ///
    /// # Errors
    /// Returns the first bad index before evaluation or the failed sample.
    #[inline]
    pub fn paired_change(
        self,
        from: usize,
        to: usize,
    ) -> Result<PairedChange<'s, T>, PairedChangeError<'s, T>> {
        let times = self.scenario.course.offsets;
        let offset = |index: usize| {
            times.get(index).copied().ok_or(PairedChangeError::Index {
                index,
                len: times.len(),
            })
        };
        let offsets = [offset(from)?, offset(to)?];
        let start = self
            .bounded(from, offsets[0])
            .map_err(PairedChangeError::Sample)?;
        let end = if from == to {
            start
        } else {
            self.bounded(to, offsets[1])
                .map_err(PairedChangeError::Sample)?
        };
        let [lower, upper] = if start.0 == end.0 {
            [T::ZERO; 2]
        } else {
            start.1.change_to(end.1)
        };
        let delta = end.1.corners[0] - start.1.corners[0];
        Ok(PairedChange {
            indices: [from, to],
            offsets,
            change: ScenarioRange::new(self.scenario.id, Dimensionless::from_base(delta)),
            lower: Dimensionless::from_base(lower),
            upper: Dimensionless::from_base(upper),
        })
    }
}

impl<'s, T: RealField, const N: usize> ResponseScenarios<'_, 's, T, N> {
    /// Hull of within-scenario changes. After k rows the extrema are over
    /// precisely those k differences, so a crossing cannot splice paths.
    /// There is no probability weighting or cumulative effect.
    ///
    /// # Errors
    /// Rejects invalid indices and any failed endpoint in any scenario.
    #[inline]
    pub fn paired_change(
        self,
        from: usize,
        to: usize,
    ) -> Result<PairedChange<'s, T>, PairedChangeError<'s, T>> {
        let mut paths = self.trajectories();
        let mut result = paths
            .next()
            .expect("validated nonempty scenario set")
            .paired_change(from, to)?;
        for path in paths {
            let row = path.paired_change(from, to)?;
            result.change.include(row.change.min_id, row.change.min);
            if row.lower < result.lower {
                result.lower = row.lower;
            }
            if row.upper > result.upper {
                result.upper = row.upper;
            }
        }
        Ok(result)
    }
}
