use std::num::{NonZeroU32, NonZeroU64};

use aequitas::systems::si::{
    quantities::{ElectricPotential, MolarConcentration, ThermodynamicTemperature, Time},
    units::{DegreeCelsius, MicromolePerLiter, Second, Volt},
};
use eunomia::RealField;
use panacea_core::{
    AssayConditions, AssayContext, AssayError, AssayMethod, AssayReagent, BindingSite, CompoundId,
    InhibitionMode, Measure, Ph, ProteinConformation, TargetId, TaxonId,
};
use proptest::prelude::*;
use tracing::info_span;

mod common;
use common::{affinity_fixture, traced};

#[test]
fn structured_observation_retains_independent_conditions() {
    traced(|| {
        let assay_host = TaxonId(NonZeroU32::new(10090).unwrap());
        let (substrates, inhibitors) = info_span!("arrange").in_scope(|| {
            (
                [
                    AssayReagent {
                        compound: CompoundId::PubChem(NonZeroU64::new(2).unwrap()),
                        concentration: Some(MolarConcentration::from_unit::<MicromolePerLiter>(
                            1_000.0_f64,
                        )),
                    },
                    AssayReagent {
                        compound: CompoundId::PubChem(NonZeroU64::new(3).unwrap()),
                        concentration: None,
                    },
                ],
                [AssayReagent {
                    compound: CompoundId::PubChem(NonZeroU64::MIN),
                    concentration: Some(MolarConcentration::from_base(0.0)),
                }],
            )
        });
        let (evidence, valid) = info_span!("act").in_scope(|| {
            let evidence = affinity_fixture(AssayContext {
                method: Some(AssayMethod::SubstrateUptake),
                protocol: Some("synthetic protocol section 2"),
                conditions: AssayConditions {
                    temperature: Some(ThermodynamicTemperature::from_affine_unit::<DegreeCelsius>(
                        0.0,
                    )),
                    ph: Ph::new(7.0),
                    substrates: &substrates,
                    inhibitors: &inhibitors,
                    incubation_duration: Some(Time::from_unit::<Second>(90.0)),
                    membrane_potential: Some(ElectricPotential::from_unit::<Volt>(-0.125)),
                    expression_host: Some(assay_host),
                    conformation: Some(ProteinConformation::InwardFacing),
                    inhibition_mode: Some(InhibitionMode::Mixed),
                    binding_site: Some(BindingSite::Allosteric),
                    measurement_notes: Some("synthetic endpoint"),
                },
            });
            (evidence, evidence.is_valid())
        });
        info_span!("assert").in_scope(|| {
            assert!(valid);
            let TargetId::Protein(target) = evidence.target else {
                panic!("protein fixture")
            };
            assert_ne!(target.taxon, assay_host);
            let conditions = evidence.assay.conditions;
            assert_eq!(conditions.expression_host, Some(assay_host));
            assert_eq!(conditions.temperature.unwrap().into_base(), 273.15);
            assert_eq!(conditions.ph.unwrap().get(), 7.0);
            assert!(core::ptr::eq(conditions.substrates, &substrates[..]));
            assert_eq!(
                conditions.substrates[0].concentration.unwrap().into_base(),
                1.0
            );
            assert!(conditions.substrates[1].concentration.is_none());
            assert_eq!(
                conditions.inhibitors[0].concentration.unwrap().into_base(),
                0.0
            );
            assert_eq!(conditions.incubation_duration.unwrap().into_base(), 90.0);
            assert_eq!(conditions.membrane_potential.unwrap().into_base(), -0.125);
            assert_eq!(
                conditions.conformation,
                Some(ProteinConformation::InwardFacing)
            );
            assert_eq!(conditions.binding_site, Some(BindingSite::Allosteric));
            assert_eq!(conditions.inhibition_mode, Some(InhibitionMode::Mixed));
            assert_eq!(evidence.measure, Measure::Ic50);
        });
    });
}

fn validate_domains<T: RealField>(negative_neighbor: T, positive_neighbor: T) {
    let missing = info_span!("arrange").in_scope(AssayConditions::default);
    let base = AssayContext {
        method: None,
        protocol: Some("documented protocol"),
        conditions: missing,
    };
    let compound = CompoundId::PubChem(NonZeroU64::MIN);
    for value in [negative_neighbor, T::NAN, T::INFINITY, -T::INFINITY] {
        let reagents = [
            AssayReagent {
                compound,
                concentration: None,
            },
            AssayReagent {
                compound,
                concentration: Some(MolarConcentration::from_base(value)),
            },
        ];
        let candidates = [
            (
                AssayConditions {
                    temperature: Some(ThermodynamicTemperature::from_base(value)),
                    ..missing
                },
                AssayError::Temperature,
            ),
            (
                AssayConditions {
                    incubation_duration: Some(Time::from_base(value)),
                    ..missing
                },
                AssayError::IncubationDuration,
            ),
            (
                AssayConditions {
                    substrates: &reagents,
                    ..missing
                },
                AssayError::SubstrateConcentration(1),
            ),
            (
                AssayConditions {
                    inhibitors: &reagents,
                    ..missing
                },
                AssayError::InhibitorConcentration(1),
            ),
        ];
        for (conditions, error) in candidates {
            let context = AssayContext { conditions, ..base };
            let (result, evidence_valid) = info_span!("act")
                .in_scope(|| (context.validate(), affinity_fixture(context).is_valid()));
            info_span!("assert").in_scope(|| {
                assert_eq!(result, Err(error));
                assert!(!evidence_valid);
            });
        }
    }
    for value in [T::NAN, T::INFINITY, -T::INFINITY] {
        let result = info_span!("act").in_scope(|| {
            AssayConditions {
                membrane_potential: Some(ElectricPotential::from_base(value)),
                ..missing
            }
            .validate()
        });
        info_span!("assert").in_scope(|| assert_eq!(result, Err(AssayError::MembranePotential)));
    }
    for value in [T::ZERO, -T::ZERO, positive_neighbor, T::max_value()] {
        let reagents = [AssayReagent {
            compound,
            concentration: Some(MolarConcentration::from_base(value)),
        }];
        let context = AssayContext {
            conditions: AssayConditions {
                temperature: Some(ThermodynamicTemperature::from_base(value)),
                incubation_duration: Some(Time::from_base(value)),
                substrates: &reagents,
                inhibitors: &reagents,
                membrane_potential: Some(ElectricPotential::from_base(-value)),
                ..missing
            },
            ..base
        };
        let (result, evidence_valid) = info_span!("act")
            .in_scope(|| (context.validate(), affinity_fixture(context).is_valid()));
        info_span!("assert").in_scope(|| {
            assert_eq!(result, Ok(()));
            assert!(evidence_valid);
        });
    }
}

#[test]
fn physical_domains_accept_zero_and_reject_its_negative_neighbor() {
    traced(|| {
        validate_domains(-f32::from_bits(1), f32::from_bits(1));
        validate_domains(-f64::from_bits(1), f64::from_bits(1));
    });
}

#[test]
fn incomplete_protocols_preserve_missing_information() {
    traced(|| {
        let legacy = info_span!("arrange").in_scope(|| AssayContext::<f64> {
            method: None,
            protocol: Some("reported format"),
            conditions: AssayConditions::default(),
        });
        let unknown = AssayContext {
            protocol: None,
            ..legacy
        };
        let method_only = AssayContext {
            method: Some(AssayMethod::EnzymeActivity),
            ..unknown
        };
        let (source_only, method_only_valid) =
            info_span!("act").in_scope(|| (legacy.validate(), method_only.validate()));
        info_span!("assert").in_scope(|| {
            assert_eq!(source_only, Ok(()));
            assert_eq!(method_only_valid, Ok(()));
            assert!(legacy.conditions.temperature.is_none());
            assert!(legacy.conditions.expression_host.is_none());
            assert!(legacy.conditions.substrates.is_empty());
        });
        for (context, error) in [
            (unknown, AssayError::MissingMethodOrProtocol),
            (
                AssayContext {
                    protocol: Some(" \t"),
                    ..method_only
                },
                AssayError::BlankProtocol,
            ),
            (
                AssayContext {
                    method: Some(AssayMethod::Reported(" ")),
                    ..legacy
                },
                AssayError::BlankMethod,
            ),
            (
                AssayContext {
                    conditions: AssayConditions {
                        conformation: Some(ProteinConformation::Reported(" ")),
                        ..legacy.conditions
                    },
                    ..legacy
                },
                AssayError::BlankConformation,
            ),
            (
                AssayContext {
                    conditions: AssayConditions {
                        measurement_notes: Some(" "),
                        ..legacy.conditions
                    },
                    ..legacy
                },
                AssayError::BlankMeasurementNotes,
            ),
        ] {
            let result = info_span!("act").in_scope(|| context.validate());
            info_span!("assert").in_scope(|| assert_eq!(result, Err(error)));
        }
    });
}

#[test]
fn ph_accepts_signed_zero_and_rejects_nonfinite_values() {
    traced(|| {
        let cases =
            info_span!("arrange").in_scope(|| [-0.0_f64, 0.0, -1.0, 15.0, f64::MAX, -f64::MAX]);
        let results = info_span!("act").in_scope(|| cases.map(Ph::new));
        info_span!("assert").in_scope(|| {
            assert_eq!(
                results.map(|ph| ph.unwrap().get().to_bits()),
                cases.map(f64::to_bits)
            );
            for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                assert!(Ph::new(value).is_none());
            }
        });
    });
}

proptest! {
    #[test]
    fn ph_preserves_finite_native_bit_patterns(a in any::<u32>(), b in any::<u64>()) {
        traced(|| {
            let (single, double) = info_span!("arrange").in_scope(|| (f32::from_bits(a), f64::from_bits(b)));
            let (single, double) = info_span!("act").in_scope(|| (Ph::new(single), Ph::new(double)));
            info_span!("assert").in_scope(|| {
                let single_expected = (a & 0x7f80_0000 != 0x7f80_0000).then_some(a);
                let double_expected = (b & 0x7ff0_0000_0000_0000 != 0x7ff0_0000_0000_0000).then_some(b);
                assert_eq!(single.map(|ph| ph.get().to_bits()), single_expected);
                assert_eq!(double.map(|ph| ph.get().to_bits()), double_expected);
            });
        });
    }
}

proptest! {
    #[test]
    fn whitespace_validation_matches_unicode_trim(
        optional_text in proptest::collection::vec(any::<char>(), 0..24),
        whitespace in "[ \t\n\r\u{2003}\u{00a0}]{0,12}",
    ) {
        traced(|| {
            let text = info_span!("arrange").in_scope(|| {
                whitespace.chars().chain(optional_text).collect::<String>()
            });
            let result = info_span!("act").in_scope(|| AssayContext::<f64> {
                method: None,
                protocol: Some(&text),
                conditions: AssayConditions::default()
            }.validate());
            info_span!("assert").in_scope(|| {
                let expected = if text.trim().is_empty() {
                    Err(AssayError::BlankProtocol)
                } else {
                    Ok(())
                };
                assert_eq!(result, expected);
            });
        });
    }

    #[test]
    fn accession_parsers_preserve_canonical_decimal_identifiers(
        suffix in "[0-9+aé١ ]{0,25}",
        cid in any::<NonZeroU64>(),
        isoform in any::<NonZeroU32>(),
    ) {
        use panacea_core::{ChemblId, ProteinId};

        traced(|| {
            let (compound, protein, valid_compound, valid_protein) = info_span!("arrange").in_scope(|| {
                (
                    format!("CHEMBL{suffix}"),
                    format!("P12345-{suffix}"),
                    format!("CHEMBL{cid}"),
                    format!("P12345-{isoform}"),
                )
            });
            let (compound, protein, valid_cid, valid_isoform) = info_span!("act").in_scope(|| {
                (
                    ChemblId::new(&compound),
                    ProteinId::new(&protein),
                    ChemblId::new(&valid_compound),
                    ProteinId::new(&valid_protein),
                )
            });
            info_span!("assert").in_scope(|| {
                let canonical_cid = suffix.parse::<NonZeroU64>().ok()
                    .filter(|number| number.to_string() == suffix);
                let canonical_isoform = suffix.parse::<NonZeroU32>().ok()
                    .filter(|number| number.to_string() == suffix);
                assert_eq!(compound.is_some(), canonical_cid.is_some());
                assert_eq!(protein.and_then(ProteinId::isoform), canonical_isoform);
                assert_eq!(valid_cid.map(ChemblId::as_str), Some(valid_compound.as_str()));
                assert_eq!(valid_isoform.and_then(ProteinId::isoform), Some(isoform));
            });
        });
    }
}
