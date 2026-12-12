use aequitas::systems::si::quantities::MolarConcentration;
use eunomia::RealField;

use crate::validation::{finite_nonnegative, finite_positive};

/// Direction and inclusivity of a reported concentration limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LimitRelation {
    /// The concentration is below the threshold.
    LessThan,
    /// The concentration is at or below the threshold.
    LessThanOrEqual,
    /// The concentration is above the threshold.
    GreaterThan,
    /// The concentration is at or above the threshold.
    GreaterThanOrEqual,
}

/// The uncertainty description supplied alongside a point estimate.
#[derive(Clone, Copy, Debug)]
pub enum ConcentrationUncertainty<T: RealField> {
    /// Reported standard deviation.
    StandardDeviation(MolarConcentration<T>),
    /// Reported standard error of the estimate.
    StandardError(MolarConcentration<T>),
    /// Interval reported without a confidence interpretation.
    ReportedInterval {
        lower: MolarConcentration<T>,
        upper: MolarConcentration<T>,
    },
    /// Confidence interval with a reported confidence level as a fraction.
    ConfidenceInterval {
        lower: MolarConcentration<T>,
        upper: MolarConcentration<T>,
        level: T,
    },
}

/// A point estimate or a one-sided limit, in Aequitas molar units.
#[derive(Clone, Copy, Debug)]
pub enum ConcentrationEstimate<T: RealField> {
    /// A central estimate with optional reported uncertainty.
    Point {
        estimate: MolarConcentration<T>,
        uncertainty: Option<ConcentrationUncertainty<T>>,
    },
    /// A censored observation.
    Limit {
        threshold: MolarConcentration<T>,
        relation: LimitRelation,
    },
}

/// Validation failure for a reported concentration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EstimateError {
    /// The point estimate or threshold must be finite and positive.
    ReferenceValue,
    /// The standard deviation or standard error must be finite and nonnegative.
    Spread,
    /// The bounds must satisfy zero ≤ lower ≤ upper < infinity.
    Interval,
    /// Confidence must be a finite fraction strictly between zero and one.
    ConfidenceLevel,
}

impl<T: RealField> ConcentrationEstimate<T> {
    /// Record a point estimate for which the source provides no uncertainty.
    ///
    /// ```
    /// use aequitas::systems::si::quantities::MolarConcentration;
    /// use panacea_core::ConcentrationEstimate;
    ///
    /// let estimate = ConcentrationEstimate::point(MolarConcentration::from_base(0.125_f32));
    /// assert_eq!(estimate.validate(), Ok(()));
    /// assert_eq!(estimate.reference_value().into_base(), 0.125);
    /// ```
    #[must_use]
    pub const fn point(estimate: MolarConcentration<T>) -> Self {
        Self::Point {
            estimate,
            uncertainty: None,
        }
    }

    /// The reported point or censoring threshold. Inspect the variant before
    /// using this value as a point estimate.
    #[must_use]
    pub const fn reference_value(self) -> MolarConcentration<T> {
        match self {
            Self::Point { estimate, .. } => estimate,
            Self::Limit { threshold, .. } => threshold,
        }
    }

    /// Validate the reference value and any reported uncertainty.
    ///
    /// # Errors
    /// Returns the first failed value-domain check.
    #[inline]
    pub fn validate(&self) -> Result<(), EstimateError> {
        if !finite_positive(self.reference_value().into_base()) {
            return Err(EstimateError::ReferenceValue);
        }
        match *self {
            Self::Point {
                uncertainty: Some(uncertainty),
                ..
            } => uncertainty.validate(),
            _ => Ok(()),
        }
    }
}

impl<T: RealField> ConcentrationUncertainty<T> {
    pub(crate) fn validate(self) -> Result<(), EstimateError> {
        match self {
            Self::StandardDeviation(spread) | Self::StandardError(spread) => {
                finite_nonnegative(spread.into_base())
                    .then_some(())
                    .ok_or(EstimateError::Spread)
            }
            Self::ReportedInterval { lower, upper } => validate_interval(lower, upper),
            Self::ConfidenceInterval {
                lower,
                upper,
                level,
            } => {
                validate_interval(lower, upper)?;
                (finite_positive(level) && level < T::ONE)
                    .then_some(())
                    .ok_or(EstimateError::ConfidenceLevel)
            }
        }
    }
}

fn validate_interval<T: RealField>(
    lower: MolarConcentration<T>,
    upper: MolarConcentration<T>,
) -> Result<(), EstimateError> {
    let (lower, upper) = (lower.into_base(), upper.into_base());
    (lower >= T::ZERO && lower <= upper && upper.is_finite())
        .then_some(())
        .ok_or(EstimateError::Interval)
}
