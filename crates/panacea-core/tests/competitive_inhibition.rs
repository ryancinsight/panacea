use aequitas::systems::si::{
    quantities::{MolarConcentration, ThermodynamicTemperature, Time},
    units::{DegreeCelsius, MicromolePerLiter, Minute},
};
use core::num::{NonZeroU32, NonZeroU64};
use eunomia::{RealField, UnitScalar};
use panacea_core::{
    Affinity, AffinityError, AssayConditions, AssayContext, AssayMethod, AssayReagent, CompoundId,
    ConcentrationEstimate, ConcentrationUncertainty, EvidenceKind, InhibitionMode, LimitRelation,
    Measure, Ph, ProteinId, ProteinTarget, TargetId, TaxonId,
    inhibition::{CompetitiveInhibition, InhibitionError},
};
use proptest::prelude::*;
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

const SUBSTRATE: CompoundId<'static> = CompoundId::PubChem(NonZeroU64::new(4297684).unwrap());
const INHIBITOR: CompoundId<'static> = CompoundId::PubChem(NonZeroU64::new(4369359).unwrap());
const SOURCE: &str = "https://doi.org/10.1186/1471-2210-12-2";

fn micromolar<T: RealField + UnitScalar>(value: f64) -> MolarConcentration<T> {
    MolarConcentration::from_unit::<MicromolePerLiter>(T::from_f64(value))
}

fn observations<'a, T: RealField + UnitScalar>(
    assay_substrates: &'a [AssayReagent<'a, T>],
) -> (Affinity<'a, T>, Affinity<'a, T>) {
    let target = TargetId::Protein(ProteinTarget {
        protein: ProteinId::new("P27487").unwrap(),
        taxon: TaxonId(NonZeroU32::new(9606).unwrap()),
    });
    let temperature = Some(ThermodynamicTemperature::from_affine_unit::<DegreeCelsius>(
        T::from_integer(37),
    ));
    let ki = Affinity {
        measure: Measure::Ki,
        concentration: ConcentrationEstimate::Point {
            estimate: micromolar(0.018),
            uncertainty: Some(ConcentrationUncertainty::StandardDeviation(micromolar(
                0.0016,
            ))),
        },
        compound: INHIBITOR,
        target,
        assay: AssayContext {
            method: Some(AssayMethod::EnzymeActivity),
            protocol: Some("Table 2, initial-rate inhibition at 37 °C"),
            conditions: AssayConditions {
                temperature,
                ph: Ph::new(T::from_f64(7.4)),
                substrates: assay_substrates,
                incubation_duration: Some(Time::from_unit::<Minute>(T::from_integer(40))),
                inhibition_mode: Some(InhibitionMode::Competitive),
                measurement_notes: Some(
                    "Substrate concentrations 120 and 1000 µM. Twelve independent Ki determinations.",
                ),
                ..AssayConditions::default()
            },
        },
        source: SOURCE,
        evidence: EvidenceKind::Derived,
    };
    let km = Affinity {
        measure: Measure::Km,
        concentration: ConcentrationEstimate::point(micromolar(209.0)),
        compound: SUBSTRATE,
        target,
        assay: AssayContext {
            method: Some(AssayMethod::EnzymeActivity),
            protocol: Some("Gly-Pro-pNA turnover at 37 °C, Results preceding Table 2"),
            conditions: AssayConditions {
                temperature,
                measurement_notes: Some("Reported as 209 ± 18 µM across three experiments."),
                ..AssayConditions::default()
            },
        },
        source: SOURCE,
        evidence: EvidenceKind::Measured,
    };
    (ki, km)
}

fn assert_fraction<T: RealField>(actual: T, reference: T) {
    assert!(actual >= T::ZERO && actual <= T::ONE);
    assert!(
        (actual - reference).abs() <= (T::from_integer(8) * T::EPSILON) * reference,
        "{actual:?} versus {reference:?}"
    );
}

fn reference_replay<T: RealField + UnitScalar>() {
    let substrate = [AssayReagent {
        compound: SUBSTRATE,
        concentration: None,
    }];
    let (ki, km) = info_span!("arrange").in_scope(|| observations::<T>(&substrate));
    let shared_ki = ki.with_assay(&ki.assay);
    let model = CompetitiveInhibition::from_affinities(&shared_ki, &km).unwrap();
    for (substrate_si, inhibitor_si, expected) in [
        (0.120, 0.0, [1.0, 0.0]),
        (0.120, 0.000_018, [329.0 / 538.0, 209.0 / 538.0]),
        (1.0, 0.000_018, [1209.0 / 1418.0, 209.0 / 1418.0]),
        (0.209, 0.000_036, [0.5, 0.5]),
    ] {
        let output = info_span!("act").in_scope(|| {
            model
                .activity_at(
                    MolarConcentration::from_base(T::from_f64(substrate_si)),
                    MolarConcentration::from_base(T::from_f64(inhibitor_si)),
                )
                .unwrap()
        });
        info_span!("assert").in_scope(|| {
            let [remaining, inhibited] = expected.map(T::from_f64);
            assert_fraction(output.remaining.into_base(), remaining);
            assert_fraction(output.inhibited.into_base(), inhibited);
            let (original_ki, original_km) = model.evidence();
            assert!(core::ptr::eq(original_ki, &shared_ki));
            assert!(core::ptr::eq(original_ki.assay, &ki.assay));
            assert!(core::ptr::eq(original_km, &km));
            assert_eq!(original_ki.evidence, EvidenceKind::Derived);
            assert_eq!(original_km.evidence, EvidenceKind::Measured);
            assert_eq!(
                core::mem::size_of_val(&model),
                2 * core::mem::size_of::<&Affinity<'_, T>>()
            );
            assert!(matches!(
                original_ki.concentration,
                ConcentrationEstimate::Point {
                    uncertainty: Some(ConcentrationUncertainty::StandardDeviation(_)),
                    ..
                }
            ));
        });
    }
}

#[test]
fn published_dpp4_parameters_predict_substrate_dependent_inhibition() {
    trace::traced(|| {
        reference_replay::<f32>();
        reference_replay::<f64>();
    });
}

#[test]
fn rejects_invalid_endpoints_modes_and_mismatched_assays() {
    trace::traced(|| {
        let substrate = [AssayReagent {
            compound: SUBSTRATE,
            concentration: None,
        }];
        let (ki, km) = info_span!("arrange").in_scope(|| observations::<f64>(&substrate));
        let errors = info_span!("act").in_scope(|| {
            let mut wrong = ki;
            wrong.measure = Measure::Ic50;
            let endpoint = CompetitiveInhibition::from_affinities(&wrong, &km).unwrap_err();
            let wrong_km = Affinity {
                measure: Measure::Kd,
                ..km
            };
            let substrate_endpoint =
                CompetitiveInhibition::from_affinities(&ki, &wrong_km).unwrap_err();
            wrong = ki;
            wrong.assay.conditions.inhibition_mode = None;
            let missing_mode = CompetitiveInhibition::from_affinities(&wrong, &km).unwrap_err();
            wrong.assay.conditions.inhibition_mode = Some(InhibitionMode::Mixed);
            let mixed = CompetitiveInhibition::from_affinities(&wrong, &km).unwrap_err();
            wrong = ki;
            wrong.assay.conditions.substrates = &[];
            let no_substrate = CompetitiveInhibition::from_affinities(&wrong, &km).unwrap_err();
            let wrong_km = Affinity {
                compound: INHIBITOR,
                ..km
            };
            let mismatch = CompetitiveInhibition::from_affinities(&ki, &wrong_km).unwrap_err();
            let mut wrong_km = km;
            wrong_km.target = TargetId::Protein(ProteinTarget {
                protein: ProteinId::new("P27487").unwrap(),
                taxon: TaxonId(NonZeroU32::new(10090).unwrap()),
            });
            let target = CompetitiveInhibition::from_affinities(&ki, &wrong_km).unwrap_err();
            let mut wrong_km = km;
            wrong_km.assay.conditions.temperature =
                Some(ThermodynamicTemperature::from_base(300.0));
            let temperature = CompetitiveInhibition::from_affinities(&ki, &wrong_km).unwrap_err();
            let mut wrong_km = km;
            wrong_km.assay.conditions.ph = Ph::new(6.0);
            let ph = CompetitiveInhibition::from_affinities(&ki, &wrong_km).unwrap_err();
            let censored = Affinity {
                concentration: ConcentrationEstimate::Limit {
                    threshold: ki.concentration.reference_value(),
                    relation: LimitRelation::LessThan,
                },
                ..ki
            };
            let censored_ki = CompetitiveInhibition::from_affinities(&censored, &km).unwrap_err();
            let censored = Affinity {
                concentration: ConcentrationEstimate::Limit {
                    threshold: km.concentration.reference_value(),
                    relation: LimitRelation::GreaterThan,
                },
                ..km
            };
            let censored_km = CompetitiveInhibition::from_affinities(&ki, &censored).unwrap_err();
            let malformed = Affinity { source: "", ..km };
            let invalid = CompetitiveInhibition::from_affinities(&ki, &malformed).unwrap_err();
            [
                endpoint,
                substrate_endpoint,
                missing_mode,
                mixed,
                no_substrate,
                mismatch,
                target,
                temperature,
                ph,
                censored_ki,
                censored_km,
                invalid,
            ]
        });
        info_span!("assert").in_scope(|| {
            assert_eq!(
                errors,
                [
                    InhibitionError::InhibitorMeasure(Measure::Ic50),
                    InhibitionError::SubstrateMeasure(Measure::Kd),
                    InhibitionError::Mode(None),
                    InhibitionError::Mode(Some(InhibitionMode::Mixed)),
                    InhibitionError::SubstrateIdentity,
                    InhibitionError::SubstrateIdentity,
                    InhibitionError::TargetIdentity,
                    InhibitionError::AssayConditions,
                    InhibitionError::AssayConditions,
                    InhibitionError::CensoredInhibitor,
                    InhibitionError::CensoredSubstrate,
                    InhibitionError::InvalidSubstrateEvidence(AffinityError::MissingSource),
                ]
            )
        });
    });
}

fn at<T: RealField + UnitScalar>([ki, km, substrate, inhibitor]: [T; 4]) -> [T; 2] {
    let reagents = [AssayReagent {
        compound: SUBSTRATE,
        concentration: None,
    }];
    let (ki, km) = info_span!("arrange").in_scope(|| {
        let (mut inhibitor_record, mut substrate_record) = observations(&reagents);
        inhibitor_record.concentration =
            ConcentrationEstimate::point(MolarConcentration::from_base(ki));
        substrate_record.concentration =
            ConcentrationEstimate::point(MolarConcentration::from_base(km));
        for evidence in [&mut inhibitor_record, &mut substrate_record] {
            evidence.evidence = EvidenceKind::Assumed;
            evidence.source = "analytical ratio fixture";
        }
        (inhibitor_record, substrate_record)
    });
    let result = info_span!("act").in_scope(|| {
        CompetitiveInhibition::from_affinities(&ki, &km)
            .unwrap()
            .activity_at(
                MolarConcentration::from_base(substrate),
                MolarConcentration::from_base(inhibitor),
            )
            .unwrap()
    });
    [result.remaining.into_base(), result.inhibited.into_base()]
}

fn verify_extremes<T: RealField + UnitScalar>(least: T, largest: T) {
    let one = T::ONE;
    let two = T::from_integer(2);
    let half = one / two;
    let inputs = [
        (
            [largest; 4],
            [two / T::from_integer(3), one / T::from_integer(3)],
        ),
        ([least, least, largest, largest], [half, half]),
        ([least, least, least, one], [two * least, one]),
        ([one, one, one, two * least], [one, least]),
        (
            [
                one,
                one,
                one,
                T::from_integer(3) * T::EPSILON / T::from_integer(4),
            ],
            [
                one - T::EPSILON / two,
                T::from_integer(3) * T::EPSILON / T::from_integer(8)
                    - T::EPSILON * T::EPSILON / T::from_integer(4),
            ],
        ),
    ];
    for (input, expected) in inputs {
        let actual = at(input);
        info_span!("assert").in_scope(|| assert_eq!(actual, expected, "inputs {input:?}"));
    }
}

#[test]
fn scaled_fractions_survive_overflow_and_retain_both_small_tails() {
    trace::traced(|| {
        verify_extremes(f32::from_bits(1), f32::MAX);
        verify_extremes(f64::from_bits(1), f64::MAX);
    });
}

#[test]
fn undefined_zero_substrate_and_invalid_free_inputs_are_rejected() {
    trace::traced(|| {
        let substrate = [AssayReagent {
            compound: SUBSTRATE,
            concentration: None,
        }];
        let (ki, km) = info_span!("arrange").in_scope(|| observations::<f64>(&substrate));
        let model = CompetitiveInhibition::from_affinities(&ki, &km).unwrap();
        let c = MolarConcentration::from_base;
        for invalid in [0.0, -0.0, -1.0, f64::NAN, f64::INFINITY] {
            let output = info_span!("act").in_scope(|| model.activity_at(c(invalid), c(1.0)));
            info_span!("assert").in_scope(|| {
                assert_eq!(
                    output.unwrap_err(),
                    InhibitionError::InvalidSubstrateConcentration
                )
            });
        }
        for invalid in [-1.0, f64::NAN, f64::INFINITY] {
            let output = info_span!("act").in_scope(|| model.activity_at(c(1.0), c(invalid)));
            info_span!("assert").in_scope(|| {
                assert_eq!(
                    output.unwrap_err(),
                    InhibitionError::InvalidInhibitorConcentration
                )
            });
        }
    });
}

fn check_integer_ratio<T: RealField + UnitScalar>(ki: u16, km: u16, s: u16, i: u16) {
    let actual = at([ki, km, s, i].map(|n| T::from_integer(i64::from(n))));
    info_span!("assert").in_scope(|| {
        let active = u32::from(ki) * (u32::from(km) + u32::from(s));
        let inhibited = u32::from(km) * u32::from(i);
        let total = T::from_integer(i64::from(active + inhibited));
        for (fraction, numerator) in actual.into_iter().zip([active, inhibited]) {
            assert_fraction(fraction, T::from_integer(i64::from(numerator)) / total);
        }
    });
}

proptest! {
    #[test]
    fn agrees_with_independent_cross_multiplied_integer_reference(
        ki in 1u16..=511, km in 1u16..=511, substrate in 1u16..=511, inhibitor in 0u16..=511,
    ) {
        trace::traced(|| {
            check_integer_ratio::<f32>(ki, km, substrate, inhibitor);
            check_integer_ratio::<f64>(ki, km, substrate, inhibitor);
        });
    }
}
