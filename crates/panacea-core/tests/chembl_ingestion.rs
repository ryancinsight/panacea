#![cfg(feature = "chembl")]

use panacea_core::{
    CompoundId, ConcentrationEstimate, EvidenceKind, LimitRelation, Measure, TargetId,
    chembl::{ChemblEvidence, ChemblSources, IngestError},
};
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

const SOURCES: ChemblSources<'static> = ChemblSources {
    status: include_str!("fixtures/chembl37/status.json"),
    activity: include_str!("fixtures/chembl37/activity.json"),
    assay: include_str!("fixtures/chembl37/assay.json"),
    target: include_str!("fixtures/chembl37/target.json"),
};

#[test]
fn real_sources_round_trip_without_losing_roles_or_fields() {
    trace::traced(|| {
        let path = info_span!("arrange").in_scope(|| {
            let nonce = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            std::env::temp_dir().join(format!(
                "panacea-chembl-{}-{nonce}.json",
                std::process::id()
            ))
        });
        let (evidence, archived) = info_span!("act").in_scope(|| {
            let evidence = ChemblEvidence::<f64>::ingest(SOURCES).unwrap();
            let mut file = std::fs::File::options()
                .write(true)
                .create_new(true)
                .open(&path)
                .unwrap();
            evidence.write_snapshot(&mut file).unwrap();
            drop(file);
            let mut read_only = std::fs::File::open(&path).unwrap();
            assert!(matches!(
                evidence.write_snapshot(&mut read_only),
                Err(IngestError::Write(_))
            ));
            let archived = std::fs::read_to_string(&path).unwrap();
            std::fs::remove_file(&path).unwrap();
            (evidence, archived)
        });
        info_span!("assert").in_scope(|| {
            let provenance = evidence.provenance();
            assert_eq!(provenance.release, "ChEMBL_37");
            assert_eq!(provenance.activity_id.get(), 2697089);
            assert_eq!(provenance.assay_id, "CHEMBL1061436");
            assert_eq!(provenance.document_id, "CHEMBL1152960");
            assert_eq!(provenance.target_id, "CHEMBL251");
            assert_eq!(provenance.potential_duplicate, Some(true));
            assert_eq!(provenance.assay_taxon.unwrap().0.get(), 9606);
            let restored = ChemblEvidence::<f64>::read_snapshot(&archived).unwrap();
            assert_eq!(restored.provenance(), provenance);
            let source = restored.source_json();
            assert_eq!(source.status, SOURCES.status.trim());
            assert_eq!(source.activity, SOURCES.activity.trim());
            assert_eq!(source.assay, SOURCES.assay.trim());
            assert_eq!(source.target, SOURCES.target.trim());
            let observation = restored.affinity();
            let notes = evidence
                .affinity()
                .assay
                .conditions
                .measurement_notes
                .unwrap();
            let offset = SOURCES.assay.find(notes).unwrap();
            assert_eq!(notes.as_ptr(), SOURCES.assay[offset..].as_ptr());

            assert_eq!(observation.measure, Measure::Ki);
            assert_eq!(observation.source, "CHEMBL1152960");
            assert_eq!(observation.assay.protocol, Some("CHEMBL1061436"));
            assert!(observation.assay.conditions.expression_host.is_none());
            assert!(observation.assay.conditions.temperature.is_none());
            assert_eq!(observation.evidence, EvidenceKind::Measured);
            let CompoundId::Chembl(id) = observation.compound else {
                panic!("ChEMBL molecule expected")
            };
            assert_eq!(id.as_str(), "CHEMBL113");
            let TargetId::Protein(target) = observation.target else {
                panic!("single protein expected")
            };
            assert_eq!(target.protein.accession(), "P29274");
            assert_eq!(target.taxon.0.get(), 9606);
            let ConcentrationEstimate::Point {
                estimate,
                uncertainty,
            } = observation.concentration
            else {
                panic!("source reported equality")
            };
            assert!(uncertainty.is_none());
            assert_eq!(
                estimate.into_base().to_bits(),
                (18_100.0_f64 * 1e-6_f64).to_bits()
            );
            let narrow = ChemblEvidence::<f32>::read_snapshot(&archived).unwrap();
            assert_eq!(
                narrow
                    .affinity()
                    .concentration
                    .reference_value()
                    .into_base()
                    .to_bits(),
                (18_100.0_f32 * 1e-6_f32).to_bits()
            );
        });
    });
}

#[test]
fn rejects_mismatches_unsupported_rows_and_future_schema() {
    trace::traced(|| {
        let mismatch = SOURCES.assay.replace("CHEMBL251", "CHEMBL250");
        let interval = SOURCES.activity.replace(
            "\"standard_upper_value\": null",
            "\"standard_upper_value\": \"20000.0\"",
        );
        let unsupported = SOURCES.activity.replace(
            "\"standard_type\": \"Ki\"",
            "\"standard_type\": \"Activity\"",
        );
        let untrusted_target = SOURCES
            .assay
            .replace("\"confidence_score\": 9", "\"confidence_score\": 8");
        let unknown = SOURCES.activity.replace(
            "\"standard_relation\": \"=\"",
            "\"standard_relation\": \"~\"",
        );
        for (sources, expected) in [
            (
                ChemblSources {
                    assay: &mismatch,
                    ..SOURCES
                },
                "mismatch",
            ),
            (
                ChemblSources {
                    activity: &interval,
                    ..SOURCES
                },
                "unsupported",
            ),
            (
                ChemblSources {
                    activity: &unsupported,
                    ..SOURCES
                },
                "unsupported",
            ),
            (
                ChemblSources {
                    assay: &untrusted_target,
                    ..SOURCES
                },
                "unsupported",
            ),
            (
                ChemblSources {
                    activity: &unknown,
                    ..SOURCES
                },
                "unsupported",
            ),
        ] {
            let result = info_span!("act").in_scope(|| ChemblEvidence::<f64>::ingest(sources));
            info_span!("assert").in_scope(|| match expected {
                "mismatch" => assert!(matches!(result, Err(IngestError::Mismatch(_)))),
                _ => assert!(matches!(result, Err(IngestError::Unsupported(_)))),
            });
        }

        let limit = SOURCES.activity.replace(
            "\"standard_relation\": \"=\"",
            "\"standard_relation\": \"<=\"",
        );
        let evidence = ChemblEvidence::<f64>::ingest(ChemblSources {
            activity: &limit,
            ..SOURCES
        })
        .unwrap();
        assert!(matches!(
            evidence.affinity().concentration,
            ConcentrationEstimate::Limit {
                relation: LimitRelation::LessThanOrEqual,
                ..
            }
        ));
        let mut archive = Vec::new();
        evidence.write_snapshot(&mut archive).unwrap();
        let future = String::from_utf8(archive)
            .unwrap()
            .replace("\"schema_version\":1", "\"schema_version\":2");
        assert!(matches!(
            ChemblEvidence::<f64>::read_snapshot(&future),
            Err(IngestError::SchemaVersion(2))
        ));
    });
}

#[test]
fn escaped_micromolar_values_use_the_native_provider_scale() {
    trace::traced(|| {
        let activity = SOURCES
            .activity
            .replace(
                "\"standard_units\": \"nM\"",
                "\"standard_units\": \"\\u00b5M\"",
            )
            .replace(
                "\"standard_value\": \"18100.0\"",
                "\"standard_value\": \"18.1\"",
            );
        let evidence = ChemblEvidence::<f32>::ingest(ChemblSources {
            activity: &activity,
            ..SOURCES
        })
        .unwrap();
        assert_eq!(
            evidence
                .affinity()
                .concentration
                .reference_value()
                .into_base()
                .to_bits(),
            (18.1_f32 * 1e-3_f32).to_bits()
        );
    });
}

#[test]
fn whitespace_description_remains_in_archive_without_becoming_a_condition() {
    trace::traced(|| {
        let assay = info_span!("arrange").in_scope(|| {
            let mut assay: serde_json::Value = serde_json::from_str(SOURCES.assay).unwrap();
            assay["description"] = serde_json::Value::String(" \u{2003}\t\n".repeat(128));
            serde_json::to_string(&assay).unwrap()
        });
        let (evidence, archive) = info_span!("act").in_scope(|| {
            let evidence = ChemblEvidence::<f64>::ingest(ChemblSources {
                assay: &assay,
                ..SOURCES
            })
            .unwrap();
            let mut archive = Vec::new();
            evidence.write_snapshot(&mut archive).unwrap();
            (evidence, String::from_utf8(archive).unwrap())
        });
        info_span!("assert").in_scope(|| {
            let restored = ChemblEvidence::<f32>::read_snapshot(&archive).unwrap();
            assert_eq!(evidence.affinity().assay.conditions.measurement_notes, None);
            assert_eq!(restored.affinity().assay.conditions.measurement_notes, None);
            assert_eq!(restored.source_json().assay, assay);
        });
    });
}

#[test]
fn rejects_unrepresentable_values_before_writing_a_snapshot() {
    trace::traced(|| {
        for value in ["0", "-1", "NaN", "1e100", "1e-40", "unreported"] {
            let activity = SOURCES.activity.replace(
                "\"standard_value\": \"18100.0\"",
                &format!("\"standard_value\": \"{value}\""),
            );
            let result = ChemblEvidence::<f32>::ingest(ChemblSources {
                activity: &activity,
                ..SOURCES
            });
            assert!(
                matches!(
                    result,
                    Err(IngestError::Invalid("standard_value") | IngestError::Affinity(_))
                ),
                "{value}"
            );
        }
    });
}
