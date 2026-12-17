use aequitas::{
    systems::si::{
        quantities::{AmountOfSubstance, MolarConcentration, Time},
        units::{MicromolePerLiter, Minute, Mole},
    },
    unit::{Prefixed, prefixes::Pico},
};
use core::num::{NonZeroU32, NonZeroU64};
use eunomia::{RealField, UnitScalar};
use panacea_core::{
    Affinity, AffinityError, AssayConditions, AssayContext, AssayMethod, AssayReagent, CompoundId,
    ConcentrationEstimate, ConcentrationUncertainty, EvidenceKind, LimitRelation, Measure,
    ProteinId, ProteinTarget, TargetId, TaxonId,
    transport::{
        CapacityUncertainty, MolarAmountRate, SaturableUptake, UptakeCapacity, UptakeError,
        UptakeFit,
    },
};
use proptest::prelude::*;
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

const SUBSTRATE: CompoundId<'static> = CompoundId::PubChem(NonZeroU64::new(108223).unwrap());
const SOURCE: &str = "https://doi.org/10.3168/jds.2011-4430";

fn observation<'a, T: RealField + UnitScalar>(
    substrates: &'a [AssayReagent<'a, T>],
) -> Affinity<'a, T> {
    Affinity {
        measure: Measure::Km,
        concentration: ConcentrationEstimate::Point {
            estimate: micromolar(11_700),
            uncertainty: Some(ConcentrationUncertainty::ReportedInterval {
                lower: micromolar(7_900),
                upper: micromolar(17_800),
            }),
        },
        compound: SUBSTRATE,
        target: TargetId::Protein(ProteinTarget {
            protein: ProteinId::new("P11166").unwrap(),
            taxon: TaxonId(NonZeroU32::new(9606).unwrap()),
        }),
        assay: AssayContext {
            method: Some(AssayMethod::SubstrateUptake),
            protocol: Some(
                "Kinetic Analysis of Bovine and Human GLUT1 in Xenopus Oocytes, p. 1193",
            ),
            conditions: AssayConditions {
                substrates,
                incubation_duration: Some(Time::from_unit::<Minute>(T::from_integer(15))),
                measurement_notes: Some(
                    "Water-injected Xenopus laevis control uptake subtracted. Five human GLUT1 assays. Results report Km 11.7 ± 3.6 mM.",
                ),
                ..AssayConditions::default()
            },
        },
        source: SOURCE,
        evidence: EvidenceKind::Measured,
    }
}

fn micromolar<T: RealField + UnitScalar>(value: i64) -> MolarConcentration<T> {
    MolarConcentration::from_unit::<MicromolePerLiter>(T::from_integer(value))
}

fn capacity<T: RealField + UnitScalar>() -> UptakeCapacity<'static, T> {
    let per_incubation = |amount| {
        AmountOfSubstance::from_unit::<Prefixed<Pico, Mole>>(T::from_integer(amount))
            / Time::from_unit::<Minute>(T::from_integer(15))
    };
    UptakeCapacity {
        estimate: per_incubation(3947),
        uncertainty: Some(CapacityUncertainty::ReportedSpread(per_incubation(790))),
        basis: "one Xenopus laevis expression oocyte",
        evidence: EvidenceKind::Measured,
    }
}

fn assert_relative<T: RealField>(actual: T, reference: T) {
    assert!(
        (actual - reference).abs() <= (T::from_integer(8) * T::EPSILON) * reference,
        "{actual:?} versus {reference:?}"
    );
}

fn replay<T: RealField + UnitScalar>() {
    let reagents = [AssayReagent {
        compound: SUBSTRATE,
        concentration: None,
    }];
    let half = info_span!("arrange").in_scope(|| observation::<T>(&reagents));
    let shared_half = half.with_assay(&half.assay);
    let fit = UptakeFit {
        half_saturation: &shared_half,
        capacity: capacity(),
    };
    let model = SaturableUptake::from_fit(&fit).unwrap();
    let mut previous = T::ZERO;
    for (donor, fraction) in [
        (0., 0.),
        (5.85, 1. / 3.),
        (11.7, 0.5),
        (23.4, 2. / 3.),
        (46.8, 0.8),
    ] {
        let rate = info_span!("act").in_scope(|| {
            model
                .rate_at(MolarConcentration::from_base(T::from_f64(donor)))
                .unwrap()
                .into_base()
        });
        info_span!("assert").in_scope(|| {
            assert_relative(rate, T::from_f64((3947e-12 / 900.) * fraction));
            assert!(rate <= fit.capacity.estimate.into_base());
            if donor > 0. {
                assert!(rate > previous);
            }
            assert!(core::ptr::eq(model.evidence(), &fit));
            assert!(core::ptr::eq(
                model.evidence().half_saturation.assay,
                &half.assay
            ));
            assert_eq!(model.evidence().half_saturation.source, SOURCE);
            assert_eq!(
                model.evidence().capacity.basis,
                "one Xenopus laevis expression oocyte"
            );
            let Some(CapacityUncertainty::ReportedSpread(spread)) =
                model.evidence().capacity.uncertainty
            else {
                panic!("source spread")
            };
            assert_relative(spread.into_base(), T::from_f64(790e-12 / 900.));
        });
        previous = rate;
    }
}

#[test]
fn published_glut1_fit_replays_input_sensitive_rates() {
    trace::traced(|| {
        replay::<f32>();
        replay::<f64>();
    });
}

#[test]
fn rejects_invalid_fit_fields_and_donor_even_when_capacity_is_zero() {
    trace::traced(|| {
        let half = info_span!("arrange").in_scope(|| observation::<f64>(&[]));
        let fit = UptakeFit {
            half_saturation: &half,
            capacity: capacity(),
        };
        info_span!("act").in_scope(|| {
            assert!(SaturableUptake::from_fit(&fit).is_ok());
        });

        let substrate = AssayReagent {
            compound: SUBSTRATE,
            concentration: None,
        };
        let another = AssayReagent {
            compound: CompoundId::PubChem(NonZeroU64::MIN),
            concentration: None,
        };
        let multiple = [substrate, another];
        let errors = info_span!("act").in_scope(|| {
            let mut wrong = half;
            wrong.source = "";
            let invalid = SaturableUptake::from_fit(&UptakeFit {
                half_saturation: &wrong,
                ..fit
            })
            .unwrap_err();
            wrong = half;
            wrong.measure = Measure::Kd;
            let measure = SaturableUptake::from_fit(&UptakeFit {
                half_saturation: &wrong,
                ..fit
            })
            .unwrap_err();
            wrong = half;
            wrong.concentration = ConcentrationEstimate::Limit {
                threshold: half.concentration.reference_value(),
                relation: LimitRelation::GreaterThan,
            };
            let censored = SaturableUptake::from_fit(&UptakeFit {
                half_saturation: &wrong,
                ..fit
            })
            .unwrap_err();
            wrong = half;
            wrong.assay.method = Some(AssayMethod::EnzymeActivity);
            let method = SaturableUptake::from_fit(&UptakeFit {
                half_saturation: &wrong,
                ..fit
            })
            .unwrap_err();
            wrong = observation(&multiple);
            let substrates = SaturableUptake::from_fit(&UptakeFit {
                half_saturation: &wrong,
                ..fit
            })
            .unwrap_err();
            wrong.assay.conditions.substrates = &multiple[1..];
            let substrate = SaturableUptake::from_fit(&UptakeFit {
                half_saturation: &wrong,
                ..fit
            })
            .unwrap_err();
            let wrong_fit = UptakeFit {
                capacity: UptakeCapacity {
                    basis: "  ",
                    ..fit.capacity
                },
                ..fit
            };
            let basis = SaturableUptake::from_fit(&wrong_fit).unwrap_err();
            [
                invalid, measure, censored, method, substrates, substrate, basis,
            ]
        });
        info_span!("assert").in_scope(|| {
            assert_eq!(
                errors,
                [
                    UptakeError::InvalidEvidence(AffinityError::MissingSource),
                    UptakeError::Measure(Measure::Kd),
                    UptakeError::CensoredHalfSaturation,
                    UptakeError::Method(Some(AssayMethod::EnzymeActivity)),
                    UptakeError::SubstrateIdentity,
                    UptakeError::SubstrateIdentity,
                    UptakeError::MissingCapacityBasis,
                ]
            );
        });
        let zero_fit = UptakeFit {
            capacity: UptakeCapacity {
                estimate: MolarAmountRate::from_base(0.0),
                ..fit.capacity
            },
            ..fit
        };
        let zero = SaturableUptake::from_fit(&zero_fit).unwrap();
        for value in [-1.0, f64::NEG_INFINITY, f64::INFINITY, f64::NAN] {
            let (capacity_error, spread_error, donor_error) = {
                let span = info_span!("act");
                let _guard = span.enter();
                let quantity: MolarAmountRate<f64> = MolarAmountRate::from_base(value);
                let invalid_capacity = UptakeFit {
                    capacity: UptakeCapacity {
                        estimate: quantity,
                        ..fit.capacity
                    },
                    ..fit
                };
                let invalid_spread = UptakeFit {
                    capacity: UptakeCapacity {
                        uncertainty: Some(CapacityUncertainty::ReportedSpread(quantity)),
                        ..fit.capacity
                    },
                    ..fit
                };
                (
                    SaturableUptake::from_fit(&invalid_capacity).unwrap_err(),
                    SaturableUptake::from_fit(&invalid_spread).unwrap_err(),
                    zero.rate_at(MolarConcentration::from_base(value))
                        .unwrap_err(),
                )
            };
            info_span!("assert").in_scope(|| {
                assert_eq!(capacity_error, UptakeError::Capacity);
                assert_eq!(spread_error, UptakeError::CapacityUncertainty);
                assert_eq!(donor_error, UptakeError::DonorConcentration);
            });
        }
        let output = info_span!("act")
            .in_scope(|| zero.rate_at(MolarConcentration::from_base(12.0)).unwrap());
        info_span!("assert").in_scope(|| assert_eq!(output.into_base().to_bits(), 0));
    });
}

fn rate<T: RealField + UnitScalar>(maximum: T, half: T, donor: T) -> T {
    let observation = Affinity {
        concentration: ConcentrationEstimate::point(MolarConcentration::from_base(half)),
        ..observation(&[])
    };
    let fit = UptakeFit {
        half_saturation: &observation,
        capacity: UptakeCapacity {
            estimate: MolarAmountRate::from_base(maximum),
            uncertainty: None,
            basis: "one specimen",
            evidence: EvidenceKind::Assumed,
        },
    };
    SaturableUptake::from_fit(&fit)
        .unwrap()
        .rate_at(MolarConcentration::from_base(donor))
        .unwrap()
        .into_base()
}

fn extremes<T: RealField + UnitScalar>(max: T, least: T, below_one: T, above_one: T) {
    let two = T::ONE + T::ONE;
    for (capacity, half, donor, expected) in [
        (max, max, max, max / two),
        (max, max, least, least),
        (max, least, max, max),
        (two, least, least, T::ONE),
        (two, T::ONE, below_one, T::ONE - T::EPSILON / two),
        (least, T::ONE, T::ONE, T::ZERO),
        (T::from_integer(3) * least, T::ONE, T::ONE, two * least),
    ] {
        let inputs = info_span!("arrange").in_scope(|| (capacity, half, donor));
        let actual = info_span!("act").in_scope(|| rate(inputs.0, inputs.1, inputs.2));
        info_span!("assert").in_scope(|| assert_eq!(actual, expected));
    }
    let above = info_span!("act").in_scope(|| rate(two, T::ONE, above_one));
    info_span!("assert").in_scope(|| assert!(above >= T::ONE && above <= above_one));
}

#[test]
fn scaled_flux_survives_native_range_and_rounding_edges() {
    trace::traced(|| {
        extremes(
            f32::MAX,
            f32::from_bits(1),
            1.0_f32.next_down(),
            1.0_f32.next_up(),
        );
        extremes(
            f64::MAX,
            f64::from_bits(1),
            1.0_f64.next_down(),
            1.0_f64.next_up(),
        );
    });
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 128,
        rng_seed: proptest::test_runner::RngSeed::Fixed(108223),
        failure_persistence: None,
        ..ProptestConfig::default()
    })]
    #[test]
    fn native_flux_agrees_with_integer_ratio(capacity in 0_u32..512, half in 1_u32..512, donor in 0_u32..512) {
        trace::traced(|| {
            let (numerator, denominator) = info_span!("arrange").in_scope(|| (capacity * donor, half + donor));
            let actual = info_span!("act").in_scope(|| [
                f64::from(rate(capacity as f32, half as f32, donor as f32)),
                rate(f64::from(capacity), f64::from(half), f64::from(donor)),
            ]);
            info_span!("assert").in_scope(|| {
                let reference = f64::from(numerator) / f64::from(denominator);
                for (computed, epsilon) in actual.into_iter().zip([f64::from(f32::EPSILON), f64::EPSILON]) {
                    assert!(computed >= 0.0 && computed <= f64::from(capacity));
                    assert!((computed - reference).abs() <= 3.0 * epsilon * reference);
                }
            });
        });
    }
}

#[cfg(feature = "compartment-pk")]
mod brain {
    use aequitas::systems::si::quantities::{
        Dimensionless, FirstOrderRateConstant, Time, Volume, VolumetricFlowRate,
    };
    use horae::{system::ExplicitSystem, time::Instant};
    use panacea_core::pk::{
        brain_exposure::{BrainBarrier, BrainExposure, CompetitiveEfflux, STATE_LEN},
        oral_exposure::{OralExposure, OralRates},
    };

    use super::*;

    fn compare<T: RealField + UnitScalar>() {
        for (maximum, half, donor, expected) in
            [(12., 2., 2., 6.), (10., 7., 1., 1.25), (18., 9., 3., 4.5)]
        {
            let [maximum, half, donor, expected] =
                [maximum, half, donor, expected].map(T::from_f64);
            let (model, time, state) = info_span!("arrange").in_scope(|| {
                let efflux = CompetitiveEfflux::new(
                    MolarAmountRate::from_base(maximum),
                    MolarConcentration::from_base(half),
                    MolarConcentration::from_base(T::ZERO),
                    MolarConcentration::from_base(T::ONE),
                )
                .unwrap();
                let oral = OralExposure::new(
                    OralRates {
                        absorption: FirstOrderRateConstant::from_base(T::ZERO),
                        elimination: FirstOrderRateConstant::from_base(T::ZERO),
                    },
                    Volume::from_base(T::ONE),
                    Dimensionless::from_base(T::ONE),
                )
                .unwrap();
                let barrier =
                    BrainBarrier::new(VolumetricFlowRate::from_base(T::ZERO), Some(efflux))
                        .unwrap();
                (
                    BrainExposure::new(
                        oral,
                        Volume::from_base(T::ONE),
                        Dimensionless::from_base(T::ONE),
                        barrier,
                    )
                    .unwrap(),
                    Instant::new(Time::from_base(T::ZERO)).unwrap(),
                    [T::ZERO, T::ZERO, T::ZERO, T::ZERO, donor, T::ZERO],
                )
            });
            let (uptake, derivatives) = info_span!("act").in_scope(|| {
                let mut derivatives = [T::NAN; STATE_LEN];
                model.evaluate(time, &state, &mut derivatives).unwrap();
                (rate(maximum, half, donor), derivatives)
            });
            info_span!("assert").in_scope(|| {
                assert_eq!(uptake, expected);
                assert_eq!(
                    derivatives,
                    [T::ZERO, uptake, T::ZERO, T::ZERO, -uptake, donor]
                );
            });
        }
    }

    #[test]
    fn one_site_flux_matches_conserved_brain_efflux_with_no_competitor() {
        trace::traced(|| {
            compare::<f32>();
            compare::<f64>();
        });
    }
}
