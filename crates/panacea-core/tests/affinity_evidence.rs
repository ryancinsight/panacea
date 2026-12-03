use aequitas::systems::si::quantities::MolarConcentration;
use eunomia::RealField;
use panacea_core::{AssayConditions, AssayContext, AssayMethod};
use tracing::info_span;

mod common;
use common::{affinity_fixture, traced};

#[test]
fn borrowed_assay_drives_the_same_validation_with_less_record_storage() {
    use panacea_core::{AffinityError, ConcentrationEstimate};

    traced(|| {
        let original = info_span!("arrange").in_scope(|| {
            affinity_fixture(AssayContext {
                method: Some(AssayMethod::EnzymeActivity),
                protocol: Some("synthetic study"),
                conditions: AssayConditions::default(),
            })
        });
        let (mut first, second) = info_span!("act").in_scope(|| {
            let first = original.with_assay(&original.assay);
            let mut other = original;
            other.concentration =
                ConcentrationEstimate::point(MolarConcentration::from_base(2.0_f64));
            (first, other.with_assay(&original.assay))
        });
        info_span!("assert").in_scope(|| {
            assert!(std::ptr::eq(first.assay, second.assay));
            assert_eq!(first.validate(), original.validate());
            assert!(second.is_valid());
            assert_eq!(second.concentration.reference_value().into_base(), 2.0);
            assert!(std::mem::size_of_val(&first) < std::mem::size_of_val(&original));
            first.source = "\u{2003} \t";
            assert_eq!(first.validate(), Err(AffinityError::MissingSource));
        });
    });
}

fn verify_uncertainty<T: RealField>(below_one: T, above_zero: T) {
    use panacea_core::{
        AffinityError, ConcentrationEstimate, ConcentrationUncertainty, EstimateError,
        LimitRelation,
    };

    let amount = MolarConcentration::from_base;
    let lower = amount(T::ZERO);
    let point = amount(T::ONE);
    let upper = amount(T::ONE + T::ONE);
    let context = AssayContext {
        method: Some(AssayMethod::RadioligandBinding),
        protocol: None,
        conditions: AssayConditions::default(),
    };
    let (mut observation, cases) = info_span!("arrange").in_scope(|| {
        (
            affinity_fixture(context),
            [
                (ConcentrationEstimate::point(point), Ok(())),
                (
                    ConcentrationEstimate::Point {
                        estimate: point,
                        uncertainty: Some(ConcentrationUncertainty::StandardDeviation(amount(
                            -T::ZERO,
                        ))),
                    },
                    Ok(()),
                ),
                (
                    ConcentrationEstimate::Point {
                        estimate: point,
                        uncertainty: Some(ConcentrationUncertainty::StandardError(amount(
                            -above_zero,
                        ))),
                    },
                    Err(EstimateError::Spread),
                ),
                (
                    ConcentrationEstimate::Point {
                        estimate: point,
                        uncertainty: Some(ConcentrationUncertainty::StandardDeviation(amount(
                            T::INFINITY,
                        ))),
                    },
                    Err(EstimateError::Spread),
                ),
                (
                    ConcentrationEstimate::Point {
                        estimate: point,
                        uncertainty: Some(ConcentrationUncertainty::ConfidenceInterval {
                            lower,
                            upper,
                            level: below_one,
                        }),
                    },
                    Ok(()),
                ),
                (
                    ConcentrationEstimate::Point {
                        estimate: point,
                        uncertainty: Some(ConcentrationUncertainty::ConfidenceInterval {
                            lower,
                            upper,
                            level: above_zero,
                        }),
                    },
                    Ok(()),
                ),
                (
                    ConcentrationEstimate::Point {
                        estimate: point,
                        uncertainty: Some(ConcentrationUncertainty::ConfidenceInterval {
                            lower,
                            upper,
                            level: T::ONE,
                        }),
                    },
                    Err(EstimateError::ConfidenceLevel),
                ),
                (
                    ConcentrationEstimate::Point {
                        estimate: point,
                        uncertainty: Some(ConcentrationUncertainty::ConfidenceInterval {
                            lower,
                            upper,
                            level: T::ZERO,
                        }),
                    },
                    Err(EstimateError::ConfidenceLevel),
                ),
                (
                    ConcentrationEstimate::Point {
                        estimate: point,
                        uncertainty: Some(ConcentrationUncertainty::ReportedInterval {
                            lower: upper,
                            upper: point,
                        }),
                    },
                    Err(EstimateError::Interval),
                ),
                (
                    ConcentrationEstimate::Point {
                        estimate: point,
                        uncertainty: Some(ConcentrationUncertainty::ReportedInterval {
                            lower,
                            upper: amount(T::NAN),
                        }),
                    },
                    Err(EstimateError::Interval),
                ),
                (
                    ConcentrationEstimate::Point {
                        estimate: upper,
                        uncertainty: Some(ConcentrationUncertainty::ReportedInterval {
                            lower,
                            upper: point,
                        }),
                    },
                    Ok(()),
                ),
                (
                    ConcentrationEstimate::Limit {
                        threshold: point,
                        relation: LimitRelation::LessThan,
                    },
                    Ok(()),
                ),
                (
                    ConcentrationEstimate::Limit {
                        threshold: lower,
                        relation: LimitRelation::LessThanOrEqual,
                    },
                    Err(EstimateError::ReferenceValue),
                ),
                (
                    ConcentrationEstimate::point(lower),
                    Err(EstimateError::ReferenceValue),
                ),
            ],
        )
    });
    for (estimate, expected) in cases {
        observation.concentration = estimate;
        let (estimate_result, record_result) =
            info_span!("act").in_scope(|| (estimate.validate(), observation.validate()));
        info_span!("assert").in_scope(|| {
            assert_eq!(estimate_result, expected);
            assert_eq!(
                record_result,
                expected.map_err(AffinityError::Concentration)
            );
            assert_eq!(observation.is_valid(), expected.is_ok());
        });
    }
}

#[test]
fn concentration_uncertainty_and_censoring_preserve_source_semantics() {
    traced(|| {
        verify_uncertainty(1.0_f32.next_down(), f32::from_bits(1));
        verify_uncertainty(1.0_f64.next_down(), f64::from_bits(1));
    });
}
