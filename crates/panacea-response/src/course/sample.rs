use aequitas::systems::si::quantities::{Dimensionless, Time};
use asclepius::{ResponseError, response::pharmacology::HillError};
use eunomia::RealField;
use panacea_core::{pd::CellKillObservation, pk::PkError};

use super::ResponseCourse;
use crate::combination::union;

/// Instantaneous predictions with the complete fixed-fit and PK context.
#[derive(Clone, Copy, Debug)]
pub struct ResponseSample<'record, 'source, T: RealField, const N: usize> {
    pub course: ResponseCourse<'record, 'source, T, N>,
    pub index: usize,
    pub elapsed: Time<T>,
    pub monotherapies: [CellKillObservation<'source, T>; N],
    /// Direct kill for one tracer, independent combination kill otherwise.
    pub fraction_killed: Dimensionless<T>,
}

/// A failed sample, including the zero-based clock and agent indices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SampleError<T: RealField> {
    pub index: usize,
    pub elapsed: Time<T>,
    pub agent: usize,
    pub source: SampleFailure<T>,
}

/// The first unresolved stage for this tracer and time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SampleFailure<T> {
    Pharmacokinetics(PkError),
    /// A positive concentration would have been mistaken for a control.
    UnresolvedConcentration,
    Response(HillError),
    Combination(ResponseError<T>),
}

impl<'record, 'source, T: RealField, const N: usize> ResponseCourse<'record, 'source, T, N> {
    #[inline]
    pub(super) fn evaluate(
        self,
        index: usize,
        elapsed: Time<T>,
    ) -> Result<ResponseSample<'record, 'source, T, N>, SampleError<T>> {
        let error = |agent, source| SampleError {
            index,
            elapsed,
            agent,
            source,
        };
        let predict = |agent: usize| {
            let pk = self.exposure.tracers[agent].model;
            let c = pk
                .at(elapsed)
                .map_err(|e| error(agent, SampleFailure::Pharmacokinetics(e)))?
                .concentration;
            // exp(-kt) is strictly positive for every finite k and t.
            if c.into_base() == T::ZERO && pk.initial_amount().into_base() > T::ZERO {
                return Err(error(agent, SampleFailure::UnresolvedConcentration));
            }
            self.models[agent]
                .predict(c)
                .map_err(|e| error(agent, SampleFailure::Response(e)))
        };
        // Construction guarantees N >= 1. The first prediction initializes
        // the array without a sentinel or a second call to the provider.
        let first = predict(0)?;
        let mut monotherapies = [first; N];
        let mut kill = first.fraction_killed.into_base();
        for (agent, obs) in monotherapies.iter_mut().enumerate().skip(1) {
            *obs = predict(agent)?;
            kill = union(kill, obs.fraction_killed.into_base())
                .map_err(|e| error(agent, SampleFailure::Combination(e)))?;
        }
        Ok(ResponseSample {
            course: self,
            index,
            elapsed,
            monotherapies,
            fraction_killed: Dimensionless::from_base(kill),
        })
    }
}
