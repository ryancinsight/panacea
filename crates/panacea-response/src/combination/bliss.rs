//! Outward Bliss hull over the feasible regions of one joint exposure.
use aequitas::systems::si::quantities::Dimensionless;
use asclepius::ResponseError;
use eunomia::RealField;
use panacea_core::pd::{
    CellKillExposure, ExposureDomain, ExposureRegion, JointExposure, JointExposureError,
};

use crate::{
    DirectCellKill, IntervalError,
    direct::{PanelMismatch, match_panel},
    interval::Effects,
};

/// Joint exposure or response failure. Agent and region indices start at zero.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CombinationError<T> {
    /// The joint exposure, one of its marginals or a region failed validation.
    Domain(JointExposureError),
    /// All models must borrow the same assay record.
    AssayMismatch {
        /// First agent whose model borrows a different assay record.
        agent: usize,
    },
    /// Columns must match the models, including the source of a reported label.
    AgentMismatch {
        /// First agent whose exposure column does not match its model.
        agent: usize,
    },
    /// A monotherapy endpoint of one feasible region was unresolved.
    Endpoint {
        /// Region being evaluated. Cartesian uses zero.
        region: usize,
        /// Agent whose endpoint failed.
        agent: usize,
        /// Failure from the direct exposure interval.
        source: IntervalError<T>,
    },
    /// The combination provider rejected a partial independent fold.
    Provider {
        /// Region being evaluated. Cartesian uses zero.
        region: usize,
        /// Agent being folded into the running combination.
        agent: usize,
        /// Failure reported by the Asclepius provider.
        source: ResponseError<T>,
    },
}

/// Outward hull of the independent combination response. A gap between
/// feasible regions can make intermediate fractions unattainable.
#[derive(Clone, Copy, Debug)]
pub struct BlissInterval<'record, 'source, T: RealField, const N: usize> {
    /// Fixed monotherapy fits in agent order.
    pub models: &'record [DirectCellKill<'record, 'source, T>; N],
    /// Original joint exposure, its feasible set and evidence.
    pub exposure: &'record JointExposure<'record, 'source, T, N>,
    /// Minimum and maximum native predictions across feasible ordered corners.
    pub corner_extrema: [Dimensionless<T>; 2],
    /// Inclusive lower bound with numerical error allowance.
    pub lower: Dimensionless<T>,
    /// Inclusive upper bound with numerical error allowance.
    pub upper: Dimensionless<T>,
    /// First region furnishing the outward lower bound. Cartesian uses zero.
    pub lower_region: usize,
    /// First region furnishing the outward upper bound. Cartesian uses zero.
    pub upper_region: usize,
}

impl<'record, 'source, T: RealField, const N: usize> BlissInterval<'record, 'source, T, N> {
    /// Evaluate a joint exposure at fixed monotherapy parameters.
    ///
    /// Each partial derivative of independent kill is a product of the
    /// other survival fractions, hence nonnegative. Together with the
    /// monotone direct laws, this gives the extrema at the two ordered
    /// corners of each box. Uses the same math assumptions as
    /// [`DirectCellKill::predict_interval`]. No joint coverage is inferred.
    ///
    /// # Errors
    /// Rejects invalid constraints, mismatched records, unresolved feasible
    /// endpoints and provider failures without returning partial bounds.
    pub fn predict(
        models: &'record [DirectCellKill<'record, 'source, T>; N],
        exposure: &'record JointExposure<'record, 'source, T, N>,
    ) -> Result<Self, CombinationError<T>> {
        exposure.validate().map_err(CombinationError::Domain)?;
        match_panel(models, exposure.marginals, |record| {
            (record.agent, record.source)
        })
        .map_err(|error| match error {
            PanelMismatch::Assay(agent) => CombinationError::AssayMismatch { agent },
            PanelMismatch::Agent(agent) => CombinationError::AgentMismatch { agent },
        })?;

        let evaluate = |region, axes| evaluate_region(models, exposure.marginals, region, axes);
        let mut regions = match exposure.domain {
            ExposureDomain::Cartesian => [].iter(),
            ExposureDomain::Regions(rows) => rows.iter(),
        };
        // Validation rejects an empty region list, so None denotes only
        // the explicit Cartesian domain.
        let mut hull = evaluate(0, regions.next())?;
        let mut lower_region = 0;
        let mut upper_region = 0;
        for (region, row) in (1..).zip(regions) {
            let result = evaluate(region, Some(row))?;
            if result.lower < hull.lower {
                hull.lower = result.lower;
                lower_region = region;
            }
            if result.upper > hull.upper {
                hull.upper = result.upper;
                upper_region = region;
            }
            hull.corners[0] = hull.corners[0].min(result.corners[0]);
            hull.corners[1] = hull.corners[1].max(result.corners[1]);
        }
        Ok(Self {
            models,
            exposure,
            lower_region,
            upper_region,
            corner_extrema: hull.corners.map(Dimensionless::from_base),
            lower: Dimensionless::from_base(hull.lower),
            upper: Dimensionless::from_base(hull.upper),
        })
    }
}

/// One validated nonempty rectangle, shared by both interval APIs.
#[inline]
pub(crate) fn evaluate_region<T: RealField, const N: usize>(
    models: &[DirectCellKill<'_, '_, T>; N],
    marginals: &[CellKillExposure<'_, T>; N],
    region: usize,
    axes: Option<&ExposureRegion<T, N>>,
) -> Result<Effects<T>, CombinationError<T>> {
    let marginal = |agent: usize| {
        let bounds = match axes {
            Some(row) => row.bounds[agent],
            None => marginals[agent].bounds().map_err(|source| {
                CombinationError::Domain(JointExposureError::Marginal { agent, source })
            })?,
        };
        models[agent]
            .evaluate_bounds(bounds)
            .map_err(|source| CombinationError::Endpoint {
                region,
                agent,
                source,
            })
    };
    let mut result = (1..N).try_fold(marginal(0)?, |combined: Effects<T>, agent| {
        combined
            .combine(marginal(agent)?)
            .map_err(|source| CombinationError::Provider {
                region,
                agent,
                source,
            })
    })?;
    // Roundoff can reverse adjacent predictions. Keep the paired
    // corners intact until every agent has contributed.
    if result.corners[0] > result.corners[1] {
        result.corners.swap(0, 1);
    }
    Ok(result)
}
