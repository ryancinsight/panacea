use aequitas::systems::si::quantities::Dimensionless;
use asclepius::{
    BiologicalResponse, InvalidValue, Probability, ResponseError,
    response::composition::IndependentInsults,
};
use eunomia::RealField;

use crate::{
    AssayError, AssayMethod,
    validation::{finite_nonnegative, has_text},
};

use super::{CellKillAssayError, CellKillPanel};

/// A failed assay, observation or numerical check for the Bliss reference.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BlissError<'source, T> {
    TooFewAgents,
    MissingSource,
    MissingSpecimen,
    MissingControlBasis,
    InvalidAssay(AssayError),
    AssayMethod(Option<AssayMethod<'source>>),
    DuplicateAgent {
        first: usize,
        repeated: usize,
    },
    BlankAgent {
        index: usize,
    },
    Concentration {
        index: usize,
    },
    Fraction {
        index: usize,
        source: InvalidValue<T>,
    },
    NonzeroControl {
        index: usize,
    },
    BlankUncertainty {
        index: usize,
    },
    Provider(ResponseError<T>),
    /// Positive monotherapy effects resolved to zero in the selected scalar precision.
    UnresolvedPositiveResponse,
}

impl<'source, T: RealField, const N: usize> CellKillPanel<'_, 'source, T, N> {
    /// Qualify every record without choosing a numerical response strategy.
    ///
    /// # Errors
    /// Returns the first failing panel, assay or observation check.
    #[inline]
    pub fn validate(&self) -> Result<(), BlissError<'source, T>> {
        if N < 2 {
            return Err(BlissError::TooFewAgents);
        }
        self.assay.validate().map_err(|error| match error {
            CellKillAssayError::MissingSource => BlissError::MissingSource,
            CellKillAssayError::MissingSpecimen => BlissError::MissingSpecimen,
            CellKillAssayError::MissingControlBasis => BlissError::MissingControlBasis,
            CellKillAssayError::InvalidAssay(e) => BlissError::InvalidAssay(e),
            CellKillAssayError::AssayMethod(m) => BlissError::AssayMethod(m),
        })?;

        for (index, record) in self.monotherapies.iter().enumerate() {
            if !record.agent.has_identity() {
                return Err(BlissError::BlankAgent { index });
            }
            if let Some(first) = self.monotherapies[..index]
                .iter()
                .position(|previous| previous.agent == record.agent)
            {
                return Err(BlissError::DuplicateAgent {
                    first,
                    repeated: index,
                });
            }
            let concentration = record.concentration.map(|quantity| quantity.into_base());
            if concentration.is_some_and(|value| !finite_nonnegative(value)) {
                return Err(BlissError::Concentration { index });
            }
            let fraction = record.fraction_killed.into_base();
            Probability::new(fraction).map_err(|source| BlissError::Fraction { index, source })?;
            if concentration == Some(T::ZERO) && fraction > T::ZERO {
                return Err(BlissError::NonzeroControl { index });
            }
            if record.uncertainty.is_some_and(|value| !has_text(value)) {
                return Err(BlissError::BlankUncertainty { index });
            }
        }

        Ok(())
    }

    /// Evaluate the expected cell-kill fraction under statistically independent effects.
    ///
    /// All observations belong to the same specimen, assay and control basis.
    /// The expectation refers to the combination of the recorded monotherapy exposures.
    ///
    /// After full validation, fold in record order using the same Asclepius
    /// pairs as modeled responses. For h ≥ l the fused step h + (1 − h)l
    /// preserves h when l is zero and cannot decrease h. A sole positive
    /// effect therefore survives exactly, including a subnormal.
    ///
    /// # Errors
    /// Returns the first failing assay or observation check, or a numerical diagnostic
    /// for an unresolved or invalid expectation.
    #[inline]
    pub fn expected_kill(&self) -> Result<Dimensionless<T>, BlissError<'source, T>> {
        self.validate()?;
        // A zero effect leaves the running total unchanged. Filter only
        // after validating every record, preserving the order of all others.
        let mut active = self
            .monotherapies
            .iter()
            .filter(|r| r.fraction_killed.into_base() > T::ZERO);
        let Some(first) = active.next() else {
            return Ok(Dimensionless::from_base(T::ZERO));
        };
        let first = Probability::from_dimensionless(first.fraction_killed)
            .map_err(|source| BlissError::Provider(source.into()))?;
        let result = active
            .try_fold(first, |total, record| {
                let next = Probability::from_dimensionless(record.fraction_killed)?;
                IndependentInsults::<2>.evaluate(&[total, next])
            })
            .map_err(BlissError::Provider)?;
        if result.get() == T::ZERO {
            return Err(BlissError::UnresolvedPositiveResponse);
        }
        Ok(result.as_dimensionless())
    }
}
