#![cfg(feature = "chembl")]

use panacea_core::chembl::{ChemblEvidence, IngestError};
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

#[path = "common/chembl.rs"]
mod fixture;

#[test]
fn version_one_provenance_survives_cross_precision_replay() {
    trace::traced(|| {
        let (legacy, expected) = info_span!("arrange").in_scope(|| {
            let panacea_core::chembl::ChemblSources {
                status, activity, assay, target
            } = fixture::SOURCES;
            let legacy = format!(
                r#"{{"records":{{"target": {target}, "assay": {assay},"status": {status},"activity": {activity}}},"schema_version":1}}"#
            );
            let expected = format!(
                r#"{{"schema_version":1,"records":{{"status":{},"activity":{},"assay":{},"target":{}}}}}"#,
                status.trim(),
                activity.trim(),
                assay.trim(),
                target.trim()
            );
            (legacy, expected)
        });
        let (wide, rewritten, repeated) = info_span!("act").in_scope(|| {
            let wide = ChemblEvidence::<f64>::read_snapshot(&legacy).unwrap();
            let mut rewritten = Vec::new();
            wide.write_snapshot(&mut rewritten).unwrap();
            let rewritten = String::from_utf8(rewritten).unwrap();
            let narrow = ChemblEvidence::<f32>::read_snapshot(&rewritten).unwrap();
            assert_eq!(narrow.provenance(), wide.provenance());
            assert_eq!(
                narrow
                    .affinity()
                    .concentration
                    .reference_value()
                    .into_base()
                    .to_bits(),
                // Eunomia 0.13 applies the exact nM coefficient and rounds once,
                // giving the correctly rounded 0.0181 mol/m³. The f32 product
                // below 0.13 rounded 1e-6 first and landed one ulp low.
                0.018_1_f32.to_bits()
            );
            let mut repeated = Vec::new();
            narrow.write_snapshot(&mut repeated).unwrap();
            (wide, rewritten, repeated)
        });
        info_span!("assert").in_scope(|| {
            assert_eq!(rewritten, expected);
            assert_eq!(repeated, expected.as_bytes());
            assert_eq!(wide.provenance().activity_id.get(), 2697089);
            assert_eq!(
                wide.affinity()
                    .concentration
                    .reference_value()
                    .into_base()
                    .to_bits(),
                (18_100.0_f64 * 1e-6_f64).to_bits()
            );
            let future = expected.replacen(r#""schema_version":1"#, r#""schema_version":2"#, 1);
            assert!(matches!(
                ChemblEvidence::<f64>::read_snapshot(&future),
                Err(IngestError::SchemaVersion(2))
            ));
        });
    });
}
