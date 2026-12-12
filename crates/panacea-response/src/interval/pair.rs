//! Independent combination readouts over one continuous product domain.
use super::difference::down;
use crate::{
    CombinationError, DirectCellKill,
    combination::evaluate_region,
    direct::{PanelMismatch, match_panel},
};
use aequitas::systems::si::quantities::Dimensionless;
use eunomia::RealField;
use panacea_core::{
    ConcentrationUncertainty,
    pd::{ExposurePair, PairError},
};

/// Failure validating the product or evaluating one of its two blocks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IntervalChangeError<T> {
    Domain(PairError),
    AgentMismatch {
        agent: usize,
    },
    AssayMismatch {
        agent: usize,
    },
    Endpoint {
        offset: usize,
        source: CombinationError<T>,
    },
}

/// Signed response change over all admitted combinations of concentrations.
#[derive(Clone, Copy, Debug)]
pub struct IntervalChange<'r, 's, T: RealField, const N: usize> {
    pub pair: &'r ExposurePair<'r, 's, T, N>,
    pub models: &'r [DirectCellKill<'r, 's, T>; N],
    pub lower: Dimensionless<T>,
    pub upper: Dimensionless<T>,
    /// Union-bound guarantee conditional on calibrated marginal levels
    /// for this experiment. Absent if any level is missing.
    pub coverage_lower_bound: Option<Dimensionless<T>>,
}

impl<'r, 's, T: RealField, const N: usize> IntervalChange<'r, 's, T, N> {
    /// Bound destination minus origin for fixed fits. Monotonicity puts
    /// extrema at opposite corners of the two independent boxes. Use
    /// [named scenarios](crate::ResponseScenarios) for coupled paths.
    ///
    /// # Errors
    /// Rejects invalid domains, mismatched fits or unresolved predictions.
    #[inline]
    pub fn predict(
        models: &'r [DirectCellKill<'r, 's, T>; N],
        pair: &'r ExposurePair<'r, 's, T, N>,
    ) -> Result<Self, IntervalChangeError<T>> {
        pair.validate().map_err(IntervalChangeError::Domain)?;
        match_panel(models, pair.marginals[0], |row| (row.agent, row.source)).map_err(|error| {
            match error {
                PanelMismatch::Agent(agent) => IntervalChangeError::AgentMismatch { agent },
                PanelMismatch::Assay(agent) => IntervalChangeError::AssayMismatch { agent },
            }
        })?;
        let endpoint = |offset: usize| {
            evaluate_region(models, pair.marginals[offset], 0, None)
                .map_err(|source| IntervalChangeError::Endpoint { offset, source })
        };
        let [lower, upper] = endpoint(0)?.change_to(endpoint(1)?);
        Ok(Self {
            pair,
            models,
            lower: Dimensionless::from_base(lower),
            upper: Dimensionless::from_base(upper),
            coverage_lower_bound: coverage(pair).map(Dimensionless::from_base),
        })
    }
}

/// The union bound composes as max(0,a+b-1). For max(a,b)>=1/2,
/// Sterbenz gives an exact complement. Round the remaining subtraction
/// down so the reported guarantee can never exceed the real lower bound.
#[inline]
fn coverage<T: RealField, const N: usize>(pair: &ExposurePair<'_, '_, T, N>) -> Option<T> {
    let mut current = T::ONE;
    for record in pair.marginals.into_iter().flatten() {
        let ConcentrationUncertainty::ConfidenceInterval { level, .. } = record.uncertainty else {
            return None;
        };
        let large = current.max(level);
        current = if large < T::ONE.scale_binary(-1) {
            T::ZERO
        } else {
            down(current.min(level), T::ONE - large).max(T::ZERO)
        };
    }
    Some(current)
}
