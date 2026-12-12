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

use super::{CellKillAgent, CellKillPanel};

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
    /// Evaluate the expected cell-kill fraction under statistically independent effects.
    ///
    /// All observations belong to the same specimen, assay and control basis.
    /// The expectation refers to the combination of the recorded monotherapy exposures.
    ///
    /// # Errors
    /// Returns the first failing assay or observation check, or a numerical diagnostic
    /// for an unresolved or invalid expectation.
    pub fn expected_kill(&self) -> Result<Dimensionless<T>, BlissError<'source, T>> {
        if N < 2 {
            return Err(BlissError::TooFewAgents);
        }
        if !has_text(self.assay.source) {
            return Err(BlissError::MissingSource);
        }
        if !has_text(self.assay.specimen) {
            return Err(BlissError::MissingSpecimen);
        }
        if !has_text(self.assay.control_basis) {
            return Err(BlissError::MissingControlBasis);
        }
        self.assay
            .context
            .validate()
            .map_err(BlissError::InvalidAssay)?;
        let method = self.assay.context.method;
        if method != Some(AssayMethod::FunctionalResponse) {
            return Err(BlissError::AssayMethod(method));
        }

        let zero =
            Probability::new(T::ZERO).map_err(|source| BlissError::Provider(source.into()))?;
        let mut probabilities = [zero; N];
        let mut positive_effect = false;
        for ((index, record), probability) in self
            .monotherapies
            .iter()
            .enumerate()
            .zip(&mut probabilities)
        {
            if let CellKillAgent::Reported(label) = record.agent
                && !has_text(label)
            {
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
            *probability = Probability::new(fraction)
                .map_err(|source| BlissError::Fraction { index, source })?;
            if concentration == Some(T::ZERO) && fraction > T::ZERO {
                return Err(BlissError::NonzeroControl { index });
            }
            if record.uncertainty.is_some_and(|value| !has_text(value)) {
                return Err(BlissError::BlankUncertainty { index });
            }
            positive_effect |= fraction > T::ZERO;
        }

        let result = IndependentInsults::<N>
            .evaluate(&probabilities)
            .map_err(BlissError::Provider)?
            .get();
        if positive_effect && result == T::ZERO {
            return Err(BlissError::UnresolvedPositiveResponse);
        }
        Ok(Dimensionless::from_base(result))
    }
}
