use super::{ResponseScenarios, ScenarioSampleError, ScenarioTrajectory};
use crate::interval::Effects;
use aequitas::systems::si::quantities::{Dimensionless, MolarConcentration, Time};
use eunomia::RealField;

/// Native extrema with the first scenario attaining each value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScenarioRange<'s, Q> {
    /// Smallest native value.
    pub min: Q,
    /// First scenario attaining the smallest value.
    pub min_id: &'s str,
    /// Largest native value.
    pub max: Q,
    /// First scenario attaining the largest value.
    pub max_id: &'s str,
}

/// Both borrowed courses and worker-owned parameter snapshots use the
/// same native projection and left-to-right agent combination.
#[inline]
pub(super) fn bounded_sample<T: RealField, const N: usize>(
    index: usize,
    elapsed: Time<T>,
    kinetics: impl Fn(usize) -> panacea_core::pk::OneCompartment<T>,
    model: impl Fn(usize) -> crate::direct::Curve<T>,
) -> Result<BoundedSample<T, N>, crate::SampleError<T>> {
    super::super::sample::fold_sample(
        index,
        elapsed,
        kinetics,
        |agent, c| {
            let curve = model(agent);
            let p = curve.fraction(c)?;
            let [lower, upper] = curve.enclose(c, p);
            Ok((
                c,
                Effects {
                    corners: [p, p],
                    lower,
                    upper,
                },
            ))
        },
        Effects::combine,
    )
}

impl<'s, Q: Copy + PartialOrd> ScenarioRange<'s, Q> {
    #[inline]
    pub(super) fn new(id: &'s str, value: Q) -> Self {
        Self {
            min: value,
            max: value,
            min_id: id,
            max_id: id,
        }
    }

    #[inline]
    pub(super) fn include(&mut self, id: &'s str, value: Q) {
        if value < self.min {
            self.min = value;
            self.min_id = id;
        }
        if value > self.max {
            self.max = value;
            self.max_id = id;
        }
    }
}

/// Pointwise summary. Extrema across agents or offsets may belong to
/// different scenarios and must not be joined into a synthetic path.
#[derive(Clone, Copy, Debug)]
pub struct ScenarioEnvelope<'s, T: RealField, const N: usize> {
    /// Zero-based position in the shared schedule.
    pub index: usize,
    /// Scheduled duration from the common input event.
    pub elapsed: Time<T>,
    /// Range of each agent's modeled concentration across scenarios.
    pub concentrations: [ScenarioRange<'s, MolarConcentration<T>>; N],
    /// Range of the native combination prediction across scenarios.
    pub fraction_killed: ScenarioRange<'s, Dimensionless<T>>,
    /// Outward lower response bound at represented concentrations under
    /// the arithmetic assumptions of the direct and joint interval APIs.
    pub lower: Dimensionless<T>,
    /// Outward upper response bound under the same assumptions.
    pub upper: Dimensionless<T>,
}

pub(super) type BoundedSample<T, const N: usize> = ([MolarConcentration<T>; N], Effects<T>);

impl<'s, T: RealField, const N: usize> ScenarioTrajectory<'_, 's, T, N> {
    #[inline]
    pub(super) fn bounded(
        self,
        index: usize,
        elapsed: Time<T>,
    ) -> Result<BoundedSample<T, N>, ScenarioSampleError<'s, T>> {
        bounded_sample(
            index,
            elapsed,
            |agent| *self.course.exposure.tracers[agent].model,
            |agent| self.course.models[agent].curve(),
        )
        .map_err(|source| ScenarioSampleError {
            id: self.scenario.id,
            source,
        })
    }
}

impl<'s, T: RealField, const N: usize> ResponseScenarios<'_, 's, T, N> {
    /// Evaluate all matched alternatives before emitting each pointwise
    /// range. No failed scenario is silently omitted. A failure at one
    /// time leaves every other time independently evaluable.
    #[inline]
    pub fn envelopes(
        self,
    ) -> impl DoubleEndedIterator<
        Item = Result<ScenarioEnvelope<'s, T, N>, ScenarioSampleError<'s, T>>,
    > + ExactSizeIterator {
        self.rows[0]
            .course
            .offsets
            .iter()
            .copied()
            .enumerate()
            .map(move |(index, elapsed)| {
                let mut paths = self.trajectories();
                let first = paths.next().expect("validated nonempty set");
                let id = first.scenario.id;
                let (values, effect) = first.bounded(index, elapsed)?;
                let mut concentrations = values.map(|v| ScenarioRange::new(id, v));
                let mut fraction_killed =
                    ScenarioRange::new(id, Dimensionless::from_base(effect.corners[0]));
                let (mut lower, mut upper) = (effect.lower, effect.upper);
                // Combine within a scenario first. The pointwise hull over
                // completed rows then contains the union by set inclusion.
                for path in paths {
                    let id = path.scenario.id;
                    let (values, effect) = path.bounded(index, elapsed)?;
                    for (range, value) in concentrations.iter_mut().zip(values) {
                        range.include(id, value);
                    }
                    fraction_killed.include(id, Dimensionless::from_base(effect.corners[0]));
                    lower = lower.min(effect.lower);
                    upper = upper.max(effect.upper);
                }
                Ok(ScenarioEnvelope {
                    index,
                    elapsed,
                    concentrations,
                    fraction_killed,
                    lower: Dimensionless::from_base(lower),
                    upper: Dimensionless::from_base(upper),
                })
            })
    }
}
