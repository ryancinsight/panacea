//! Exposure uncertainty at fixed model parameters.

mod enclosure;

use aequitas::systems::si::quantities::Dimensionless;
use asclepius::response::pharmacology::HillError;
use eunomia::RealField;
use panacea_core::pd::{CellKillAgent, CellKillExposure, CellKillFit, ExposureError};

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
        let [lo, hi] = exposure.bounds().map_err(IntervalError::Exposure)?;
        let fit = self.fit();
        if fit.agent != exposure.agent
            || (matches!(fit.agent, CellKillAgent::Reported(_))
                && exposure.source != fit.assay.source)
        {
            return Err(IntervalError::AgentMismatch);
        }
        let midpoint = fit.ec50.reference_value();
        let maximum = fit.maximum.value.into_base();
        let evaluate = |c| {
            let p = self.predict(c)?.fraction_killed;
            Ok((
                p,
                enclosure::endpoint(p.into_base(), maximum, c == midpoint),
            ))
        };
        let (first, left) = evaluate(lo).map_err(IntervalError::Lower)?;
        let (last, right) = if lo == hi {
            (first, left)
        } else {
            evaluate(hi).map_err(IntervalError::Upper)?
        };
        // Hull includes both native estimates even if rounding reverses
        // two almost indistinguishable predictions.
        Ok(ResponseInterval {
            fit,
            exposure,
            endpoint_predictions: [first, last],
            lower: Dimensionless::from_base(left[0].min(right[0])),
            upper: Dimensionless::from_base(left[1].max(right[1])),
        })
    }
}
