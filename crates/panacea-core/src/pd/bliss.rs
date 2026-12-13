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
        self.validate_into(None)
    }

    /// Optionally collect validated probabilities for the registry provider.
    #[inline]
    fn validate_into(
        &self,
        mut output: Option<&mut [Probability<T>; N]>,
    ) -> Result<(), BlissError<'source, T>> {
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
            let probability = Probability::new(fraction)
                .map_err(|source| BlissError::Fraction { index, source })?;
            if concentration == Some(T::ZERO) && fraction > T::ZERO {
                return Err(BlissError::NonzeroControl { index });
            }
            if record.uncertainty.is_some_and(|value| !has_text(value)) {
                return Err(BlissError::BlankUncertainty { index });
            }
            if let Some(ref mut values) = output {
                values[index] = probability;
            }
        }

        Ok(())
    }

    /// Evaluate the expected cell-kill fraction under statistically independent effects.
    ///
    /// All observations belong to the same specimen, assay and control basis.
    /// The expectation refers to the combination of the recorded monotherapy exposures.
    ///
    /// A single positive effect among controls is returned exactly.
    /// For two or more positive effects, registry Asclepius 0.5 rounds
    /// the survival product. Small effects can lose relative accuracy
    /// or disappear. For the same fused strategy
    /// as modeled courses, use `panacea_response::expected_kill` on this panel.
    ///
    /// # Errors
    /// Returns the first failing assay or observation check, or a numerical diagnostic
    /// for an unresolved or invalid expectation.
    pub fn expected_kill(&self) -> Result<Dimensionless<T>, BlissError<'source, T>> {
        let zero =
            Probability::new(T::ZERO).map_err(|source| BlissError::Provider(source.into()))?;
        let mut probabilities = [zero; N];
        self.validate_into(Some(&mut probabilities))?;
        // Empty events are neutral. With one nonempty event the union
        // is that event, so even a subnormal probability is exact. Check
        // this only after validating every observation, including controls.
        let mut active = probabilities
            .iter()
            .map(|p| p.get())
            .filter(|&p| p > T::ZERO);
        let first = active.next().unwrap_or(T::ZERO);
        if active.next().is_none() {
            return Ok(Dimensionless::from_base(first));
        }
        let result = IndependentInsults::<N>
            .evaluate(&probabilities)
            .map_err(BlissError::Provider)?
            .get();
        if result == T::ZERO {
            return Err(BlissError::UnresolvedPositiveResponse);
        }
        Ok(Dimensionless::from_base(result))
    }
}
