#![cfg(feature = "chembl")]

use panacea_core::{
    ConcentrationEstimate, LimitRelation, Measure,
    chembl::{ChemblEvidence, ChemblSources, IngestError, SourceRecord},
};
use tracing::info_span;

#[path = "common/chembl.rs"]
mod fixture;
#[path = "common/trace.rs"]
mod trace;

use fixture::SOURCES;

#[test]
fn target_component_errors_respect_join_and_eligibility_order() {
    trace::traced(|| {
        let targets = info_span!("arrange").in_scope(|| {
            let mut target: serde_json::Value = serde_json::from_str(SOURCES.target).unwrap();
            target["target_components"] = serde_json::json!([["P29274", "PROTEIN"]]);
            let invalid_component = target.to_string();
            target["target_type"] = "PROTEIN FAMILY".into();
            let ineligible = target.to_string();
            target["target_chembl_id"] = "CHEMBL250".into();
            [invalid_component, ineligible, target.to_string()]
        });
        for (case, target) in targets.iter().enumerate() {
            let (direct, saved) = info_span!("act", case).in_scope(|| {
                let sources = ChemblSources { target, ..SOURCES };
                let archive = format!(
                    r#"{{"schema_version":1,"records":{{"status":{},"activity":{},"assay":{},"target":{target}}}}}"#,
                    sources.status, sources.activity, sources.assay
                );
                (
                    ChemblEvidence::<f64>::ingest(sources).unwrap_err(),
                    ChemblEvidence::<f64>::read_snapshot(&archive).unwrap_err(),
                )
            });
            info_span!("assert", case).in_scope(|| {
                assert_eq!(direct.to_string(), saved.to_string());
                assert!(match (case, direct) {
                    (
                        0,
                        IngestError::Json {
                            record: SourceRecord::Target,
                            error,
                        },
                    ) => {
                        error.to_string().contains("JSON object")
                    }
                    (1, IngestError::Unsupported("single-protein target")) => true,
                    (2, IngestError::Mismatch("target_chembl_id")) => true,
                    _ => false,
                });
            });
        }
    });
}

#[test]
fn compact_projection_preserves_each_relation() {
    trace::traced(|| {
        for (symbol, relation) in [
            ("=", None),
            ("<", Some(LimitRelation::LessThan)),
            ("<=", Some(LimitRelation::LessThanOrEqual)),
            (">", Some(LimitRelation::GreaterThan)),
            (">=", Some(LimitRelation::GreaterThanOrEqual)),
        ] {
            let activity = info_span!("arrange", symbol).in_scope(|| {
                SOURCES.activity.replace(
                    r#""standard_relation": "=""#,
                    &format!(r#""standard_relation": "{symbol}""#),
                )
            });
            let evidence = info_span!("act", symbol).in_scope(|| {
                ChemblEvidence::<f32>::ingest(ChemblSources {
                    activity: &activity,
                    ..SOURCES
                })
                .unwrap()
            });
            info_span!("assert", symbol).in_scope(|| {
                let affinity = evidence.affinity();
                assert_eq!(affinity.measure, Measure::Ki);
                assert_eq!(
                    affinity
                        .concentration
                        .reference_value()
                        .into_base()
                        .to_bits(),
                    // Eunomia 0.13 applies the exact nM coefficient and rounds once,
                    // giving the correctly rounded 0.0181 mol/m³. The f32 product
                    // below 0.13 rounded 1e-6 first and landed one ulp low.
                    0.018_1_f32.to_bits()
                );
                match affinity.concentration {
                    ConcentrationEstimate::Point { uncertainty, .. } => {
                        assert!(uncertainty.is_none());
                        assert_eq!(relation, None);
                    }
                    ConcentrationEstimate::Limit {
                        relation: actual, ..
                    } => {
                        assert_eq!(relation, Some(actual));
                    }
                }
            });
        }
    });
}

#[test]
#[cfg(target_pointer_width = "64")]
fn cached_evidence_fits_within_a_smaller_storage_budget() {
    trace::traced(|| {
        let baseline = info_span!("arrange").in_scope(|| [256, 280]);
        let sizes = info_span!("act").in_scope(|| {
            [
                size_of::<ChemblEvidence<'_, f32>>(),
                size_of::<ChemblEvidence<'_, f64>>(),
            ]
        });
        info_span!("assert").in_scope(|| {
            for (observed, previous) in sizes.into_iter().zip(baseline) {
                assert!(observed <= previous - size_of::<usize>(), "{sizes:?}");
            }
        });
    });
}
