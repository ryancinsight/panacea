use aequitas::systems::si::quantities::{Dimensionless, MolarConcentration, Time};
use asclepius::{ResponseError, response::pharmacology::HillError};
use eunomia::RealField;
use panacea_core::{
    pd::CellKillObservation,
    pk::{OneCompartment, PkError},
};

use super::ResponseCourse;
use crate::combination::union;

/// Instantaneous predictions with the complete fixed-fit and PK context.
#[derive(Clone, Copy, Debug)]
pub struct ResponseSample<'record, 'source, T: RealField, const N: usize> {
    /// Fits and schedule this sample was evaluated from.
    pub course: ResponseCourse<'record, 'source, T, N>,
    /// Zero-based position in the schedule.
    pub index: usize,
    /// Scheduled duration from the common time origin.
    pub elapsed: Time<T>,
    /// Direct prediction for each agent at its modeled concentration.
    pub monotherapies: [CellKillObservation<'source, T>; N],
    /// Direct kill for one tracer, independent combination kill otherwise.
    pub fraction_killed: Dimensionless<T>,
}

/// A failed sample, including the zero-based clock and agent indices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SampleError<T: RealField> {
    /// Zero-based position in the schedule.
    pub index: usize,
    /// Scheduled duration from the common time origin.
    pub elapsed: Time<T>,
    /// Agent whose tracer, fit or combination step failed.
    pub agent: usize,
    /// Stage that failed.
    pub source: SampleFailure<T>,
}

/// The first unresolved stage for this tracer and time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SampleFailure<T> {
    /// The tracer model could not be evaluated at this time.
    Pharmacokinetics(PkError),
    /// A positive concentration would have been mistaken for a control.
    UnresolvedConcentration,
    /// The direct Hill fit could not resolve this concentration.
    Response(HillError),
    /// The independent combination provider failed folding in this agent.
    Combination(ResponseError<T>),
}

impl<'record, 'source, T: RealField, const N: usize> ResponseCourse<'record, 'source, T, N> {
    #[inline]
    pub(super) fn evaluate(
        self,
        index: usize,
        elapsed: Time<T>,
    ) -> Result<ResponseSample<'record, 'source, T, N>, SampleError<T>> {
        let (monotherapies, kill) = fold_sample(
            index,
            elapsed,
            |agent| *self.exposure.tracers[agent].model,
            |agent, c| {
                self.models[agent]
                    .predict(c)
                    .map(|obs| (obs, obs.fraction_killed.into_base()))
            },
            union,
        )?;
        Ok(ResponseSample {
            course: self,
            index,
            elapsed,
            monotherapies,
            fraction_killed: Dimensionless::from_base(kill),
        })
    }
}
/// Project each real observation once, keeping either the full record
/// or only its concentration. The selected fold fixes the arithmetic
/// at compile time so point predictions incur no enclosure cost.
#[inline]
pub(super) fn fold_sample<T: RealField, V: Copy, F, const N: usize>(
    index: usize,
    elapsed: Time<T>,
    kinetics: impl Fn(usize) -> OneCompartment<T>,
    project: impl Fn(usize, MolarConcentration<T>) -> Result<(V, F), HillError>,
    combine: impl Fn(F, F) -> Result<F, ResponseError<T>>,
) -> Result<([V; N], F), SampleError<T>> {
    let error = |agent, source| SampleError {
        index,
        elapsed,
        agent,
        source,
    };
    let predict = |agent: usize| {
        let pk = kinetics(agent);
        let c = pk
            .at(elapsed)
            .map_err(|e| error(agent, SampleFailure::Pharmacokinetics(e)))?
            .concentration;
        // exp(-kt) is strictly positive for every finite k and t.
        if c.into_base() == T::ZERO && pk.initial_amount().into_base() > T::ZERO {
            return Err(error(agent, SampleFailure::UnresolvedConcentration));
        }
        project(agent, c).map_err(|e| error(agent, SampleFailure::Response(e)))
    };
    // Construction guarantees N >= 1. The first prediction initializes
    // the array without a sentinel or a second call to the provider.
    let (first, mut total) = predict(0)?;
    let mut values = [first; N];
    for (agent, value) in values.iter_mut().enumerate().skip(1) {
        let (item, effect) = predict(agent)?;
        *value = item;
        total = combine(total, effect).map_err(|e| error(agent, SampleFailure::Combination(e)))?;
    }
    Ok((values, total))
}
