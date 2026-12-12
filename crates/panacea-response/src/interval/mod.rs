//! Exposure uncertainty at fixed model parameters.

mod difference;
mod enclosure;
mod pair;
pub use pair::{IntervalChange, IntervalChangeError};

pub(crate) use difference::down;
pub(crate) use enclosure::quantum;

/// Native predictions at both ordered corners and the outward hull.
#[derive(Clone, Copy)]
pub(crate) struct Effects<T> {
    pub(crate) corners: [T; 2],
    pub(crate) lower: T,
    pub(crate) upper: T,
}

use aequitas::systems::si::quantities::{Dimensionless, MolarConcentration};
use asclepius::response::pharmacology::HillError;
use eunomia::RealField;
use panacea_core::pd::{CellKillExposure, CellKillFit, ExposureError};

use crate::DirectCellKill;

/// Predicted kill fractions conditional on the original assay and exposure.
/// The input level, if present, describes the supplied exposure statistic.
#[derive(Clone, Copy, Debug)]
pub struct ResponseInterval<'record, 'source, T: RealField> {
    /// Validated fit held fixed for this calculation.
    pub fit: &'record CellKillFit<'record, 'source, T>,
    /// Original bounds, agent, evidence status and provenance.
    pub exposure: &'record CellKillExposure<'source, T>,
    /// Native provider results in concentration order, before error allowances.
    pub endpoint_predictions: [Dimensionless<T>; 2],
    /// Inclusive lower bound with numerical error allowance.
    pub lower: Dimensionless<T>,
    /// Inclusive upper bound with numerical error allowance.
    pub upper: Dimensionless<T>,
}

/// Failure qualifying or propagating a bounded exposure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntervalError {
    Exposure(ExposureError),
    /// Registry identity or source-scoped treatment label differs.
    AgentMismatch,
    /// Lower endpoint failed, including an unresolved singleton.
    Lower(HillError),
    /// Upper endpoint failed after a successful lower evaluation.
    Upper(HillError),
}

impl<'fit, 'source, T: RealField> DirectCellKill<'fit, 'source, T> {
    /// Propagate explicit concentration bounds through the fixed Hill fit.
    ///
    /// For positive midpoint k and slope h the odds (c/k)^h increase with c.
    /// Thus the exact extrema occur at the endpoints, including zero by continuity.
    /// The numerical enclosure assumes IEEE gradual underflow and at most
    /// two ulps per native log, log1p and exp in the pinned provider.
    ///
    /// # Errors
    /// Rejects malformed exposure evidence, a different agent or an
    /// unresolved endpoint. No partial prediction is returned.
    #[inline]
    pub fn predict_interval<'record>(
        &self,
        exposure: &'record CellKillExposure<'source, T>,
    ) -> Result<ResponseInterval<'record, 'source, T>, IntervalError>
    where
        'fit: 'record,
    {
        let bounds = exposure.bounds().map_err(IntervalError::Exposure)?;
        if !self.matches_agent(exposure.agent, exposure.source) {
            return Err(IntervalError::AgentMismatch);
        }
        let effects = self.evaluate_bounds(bounds)?;
        Ok(ResponseInterval {
            fit: self.fit(),
            exposure,
            endpoint_predictions: effects.corners.map(Dimensionless::from_base),
            lower: Dimensionless::from_base(effects.lower),
            upper: Dimensionless::from_base(effects.upper),
        })
    }

    /// Outward enclosure around an already evaluated direct prediction.
    #[inline]
    pub(crate) fn enclose(&self, c: MolarConcentration<T>, p: T) -> [T; 2] {
        let fit = self.fit();
        enclosure::endpoint(
            p,
            fit.maximum.value.into_base(),
            c == fit.ec50.reference_value(),
        )
    }

    /// Caller has verified ordering, identity and feasibility.
    #[inline]
    pub(crate) fn evaluate_bounds(
        &self,
        [lo, hi]: [MolarConcentration<T>; 2],
    ) -> Result<Effects<T>, IntervalError> {
        let evaluate = |c| {
            let p = self.predict(c)?.fraction_killed.into_base();
            Ok((p, self.enclose(c, p)))
        };
        let (first, left) = evaluate(lo).map_err(IntervalError::Lower)?;
        let (last, right) = if lo == hi {
            (first, left)
        } else {
            evaluate(hi).map_err(IntervalError::Upper)?
        };
        // Hull includes both native estimates even if rounding reverses
        // two almost indistinguishable predictions.
        Ok(Effects {
            corners: [first, last],
            lower: left[0].min(right[0]),
            upper: left[1].max(right[1]),
        })
    }
}
