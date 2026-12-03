use std::{hint::black_box, mem::size_of};

use panacea_core::chembl::{ChemblEvidence, ChemblSources};

mod common;
use common::measure;

const SOURCES: ChemblSources<'static> = ChemblSources {
    status: include_str!("../tests/fixtures/chembl37/status.json"),
    activity: include_str!("../tests/fixtures/chembl37/activity.json"),
    assay: include_str!("../tests/fixtures/chembl37/assay.json"),
    target: include_str!("../tests/fixtures/chembl37/target.json"),
};

fn main() {
    let evidence = ChemblEvidence::<f64>::ingest(SOURCES).expect("valid benchmark fixture");
    let mut bytes = Vec::new();
    evidence.write_snapshot(&mut bytes).unwrap();
    let saved = std::str::from_utf8(&bytes).unwrap();
    let mut repeated_write = Vec::with_capacity(saved.len());

    measure::<5_000>("Source import", 1, || {
        black_box(ChemblEvidence::<f64>::ingest(black_box(SOURCES)).unwrap());
    });
    measure::<5_000>("Snapshot reload", 1, || {
        black_box(ChemblEvidence::<f64>::read_snapshot(black_box(saved)).unwrap());
    });
    measure::<250_000>("Cached affinity projection", 1, || {
        black_box(black_box(&evidence).affinity());
    });
    measure::<5_000>("Snapshot streaming to a reused buffer", 1, || {
        repeated_write.clear();
        evidence.write_snapshot(&mut repeated_write).unwrap();
        black_box(repeated_write.as_slice());
    });
    println!(
        "Snapshot handle: {} bytes in binary32, {} bytes in binary64",
        size_of::<ChemblEvidence<'_, f32>>(),
        size_of::<ChemblEvidence<'_, f64>>()
    );
    println!("Serialized archive: {} bytes", saved.len());
}
