#![cfg(feature = "chembl")]

use panacea_core::{
    CompoundId, ConcentrationEstimate, EvidenceKind, LimitRelation, Measure, TargetId,
    chembl::{ChemblEvidence, ChemblSources, IngestError, SourceRecord},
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

#[test]
fn rejects_positional_source_records_and_snapshot_envelopes() {
    trace::traced(|| {
        let (component, archive, positional_archive, positional_records) = info_span!("arrange")
            .in_scope(|| {
                let mut target: serde_json::Value = serde_json::from_str(SOURCES.target).unwrap();
                target["target_components"] = serde_json::json!([["P29274", "PROTEIN"]]);
                let component = target.to_string();
                let records = snapshot_with(SOURCES);
                let raw_records = format!(
                    r#"{{"status":{},"activity":{},"assay":{},"target":{}}}"#,
                    SOURCES.status, SOURCES.activity, SOURCES.assay, SOURCES.target
                );
                let positional_archive = format!("[1,{raw_records}]");
                let positional_records = format!(
                    r#"{{"schema_version":1,"records":[{},{},{},{}]}}"#,
                    SOURCES.status, SOURCES.activity, SOURCES.assay, SOURCES.target
                );
                (component, records, positional_archive, positional_records)
            });
        let (status_error, target_error, envelope_error, records_error, valid) = info_span!("act")
            .in_scope(|| {
                (
                    ChemblEvidence::<f64>::ingest(ChemblSources {
                        status: r#"["ChEMBL_37"]"#,
                        ..SOURCES
                    }),
                    ChemblEvidence::<f64>::ingest(ChemblSources {
                        target: &component,
                        ..SOURCES
                    }),
                    ChemblEvidence::<f64>::read_snapshot(&positional_archive),
                    ChemblEvidence::<f64>::read_snapshot(&positional_records),
                    ChemblEvidence::<f64>::read_snapshot(&archive),
                )
            });
        info_span!("assert").in_scope(|| {
            assert_eq!(valid.unwrap().provenance().activity_id.get(), 2697089);
            assert_json_error(status_error, SourceRecord::Status, "JSON object");
            assert_json_error(target_error, SourceRecord::Target, "JSON object");
            assert_json_error(envelope_error, SourceRecord::Snapshot, "JSON object");
            assert_json_error(records_error, SourceRecord::Snapshot, "JSON object");
        });
    });
}

#[test]
fn rejects_incomplete_qualification_guards_on_import_and_reload() {
    trace::traced(|| {
        for (record, field) in [
            (SourceRecord::Activity, "standard_upper_value"),
            (SourceRecord::Activity, "standard_text_value"),
            (SourceRecord::Activity, "upper_value"),
            (SourceRecord::Activity, "text_value"),
            (SourceRecord::Activity, "assay_variant_accession"),
            (SourceRecord::Activity, "assay_variant_mutation"),
            (SourceRecord::Assay, "variant_sequence"),
        ] {
            let incomplete = info_span!("arrange", ?record, field).in_scope(|| {
                let raw = if record == SourceRecord::Activity {
                    SOURCES.activity
                } else {
                    SOURCES.assay
                };
                let mut object: serde_json::Value = serde_json::from_str(raw).unwrap();
                assert!(
                    object
                        .as_object_mut()
                        .unwrap()
                        .remove(field)
                        .unwrap()
                        .is_null()
                );
                object.to_string()
            });
            let sources = if record == SourceRecord::Activity {
                ChemblSources {
                    activity: &incomplete,
                    ..SOURCES
                }
            } else {
                ChemblSources {
                    assay: &incomplete,
                    ..SOURCES
                }
            };
            let archive = snapshot_with(sources);
            let (imported, reloaded) = info_span!("act", ?record, field).in_scope(|| {
                (
                    ChemblEvidence::<f64>::ingest(sources),
                    ChemblEvidence::<f64>::read_snapshot(&archive),
                )
            });
            info_span!("assert", ?record, field).in_scope(|| {
                assert_json_error(imported, record, &format!("missing field `{field}`"));
                assert_json_error(reloaded, record, &format!("missing field `{field}`"));
            });
        }
    });
}

#[test]
fn attributes_duplicate_and_malformed_members_to_their_source() {
    trace::traced(|| {
        let entries = info_span!("arrange").in_scope(|| {
            [
                (
                    SOURCES
                        .activity
                        .replacen('{', r#"{"activit\u0079_id":2697089,"#, 1),
                    "duplicate field",
                ),
                (
                    SOURCES
                        .activity
                        .replace(r#""activity_id": 2697089"#, r#""activity_id": "2697089""#),
                    "invalid type",
                ),
                (format!("{}]", SOURCES.activity), "trailing characters"),
            ]
        });
        for (activity, diagnostic) in entries {
            let result = info_span!("act").in_scope(|| {
                ChemblEvidence::<f64>::ingest(ChemblSources {
                    activity: &activity,
                    ..SOURCES
                })
            });
            info_span!("assert").in_scope(|| {
                assert_json_error(result, SourceRecord::Activity, diagnostic);
            });
        }
    });
}

#[test]
fn optional_metadata_can_remain_missing() {
    trace::traced(|| {
        let assay = info_span!("arrange").in_scope(|| {
            let mut object: serde_json::Value = serde_json::from_str(SOURCES.assay).unwrap();
            let fields = object.as_object_mut().unwrap();
            assert!(fields.remove("description").is_some());
            assert!(fields.remove("assay_tax_id").is_some());
            object.to_string()
        });
        let archive = snapshot_with(ChemblSources {
            assay: &assay,
            ..SOURCES
        });
        let result = info_span!("act").in_scope(|| ChemblEvidence::<f64>::read_snapshot(&archive));
        info_span!("assert").in_scope(|| {
            let evidence = result.unwrap();
            assert_eq!(evidence.provenance().assay_taxon, None);
            assert_eq!(evidence.affinity().assay.conditions.measurement_notes, None);
            assert_eq!(evidence.source_json().assay, assay);
        });
    });
}

fn snapshot_with(sources: ChemblSources<'_>) -> String {
    format!(
        r#"{{"schema_version":1,"records":{{"status":{},"activity":{},"assay":{},"target":{}}}}}"#,
        sources.status, sources.activity, sources.assay, sources.target
    )
}

fn assert_json_error(
    result: Result<ChemblEvidence<'_, f64>, IngestError>,
    expected: SourceRecord,
    diagnostic: &str,
) {
    match result {
        Err(IngestError::Json { record, error }) => {
            assert_eq!(record, expected);
            assert!(error.to_string().contains(diagnostic), "{error}");
        }
        Ok(_) => panic!("expected {expected:?} JSON error, but import succeeded"),
        Err(error) => panic!("expected {expected:?} JSON error, got {error}"),
    }
}
