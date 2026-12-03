use std::{hint::black_box, mem::size_of, time::Instant};

use eunomia::RealField;
use panacea_core::{Affinity, AssayContext, ChemblId, InchiKey, ProteinId};

#[path = "../tests/common/validation_corpus.rs"]
mod corpus;

fn measure(label: &str, inputs: usize, mut batch: impl FnMut()) {
    const BATCHES: u32 = 250_000;
    let inputs = u32::try_from(inputs).expect("fixed corpus size fits u32");
    let mut trials = [0.0; 9];
    for trial in &mut trials {
        let start = Instant::now();
        for _ in 0..BATCHES {
            batch();
        }
        *trial = start.elapsed().as_secs_f64() * 1e9 / f64::from(BATCHES * inputs);
    }
    trials.sort_by(f64::total_cmp);
    println!(
        "{label}: {:.2} [{:.2}, {:.2}] ns/item (median [min, max])",
        trials[4], trials[0], trials[8]
    );
}

fn layout<T: RealField>(label: &str) {
    const RECORDS: usize = 1_000;
    let inline = size_of::<Affinity<'static, T>>();
    let shared = size_of::<Affinity<'static, T, &AssayContext<'static, T>>>();
    let context = size_of::<AssayContext<'static, T>>();
    println!("{label}: {inline} bytes inline, {shared} bytes shared + {context} per context");
    println!(
        "{label} for {RECORDS} records in one assay: {} bytes inline, {} bytes shared",
        RECORDS * inline,
        RECORDS * shared + context
    );
}

fn main() {
    let metadata = corpus::metadata();
    let conditions = corpus::conditions();
    let proteins: Vec<_> = corpus::PROTEINS
        .iter()
        .filter_map(|case| {
            let expected = case.expected?;
            let protein = ProteinId::new(case.input).expect("valid accession fixture");
            assert_eq!(
                (
                    protein.accession(),
                    protein.isoform().map(|isoform| isoform.get())
                ),
                expected
            );
            Some(protein)
        })
        .collect();
    measure("ChEMBL accession", corpus::CHEMBL.len(), || {
        for &(value, expected) in black_box(corpus::CHEMBL) {
            assert_eq!(black_box(ChemblId::new(value)).is_some(), expected);
        }
    });
    measure("InChIKey", corpus::INCHI_KEYS.len(), || {
        for &(value, expected) in black_box(corpus::INCHI_KEYS) {
            assert_eq!(black_box(InchiKey::new(value)).is_some(), expected);
        }
    });
    measure("UniProt accession", corpus::PROTEINS.len(), || {
        for case in black_box(corpus::PROTEINS) {
            assert_eq!(
                black_box(ProteinId::new(case.input)).is_some(),
                case.expected.is_some()
            );
        }
    });
    measure("UniProt parse and read", corpus::PROTEINS.len(), || {
        for case in black_box(corpus::PROTEINS) {
            black_box(ProteinId::new(case.input).map(|id| (id.accession(), id.isoform())));
        }
    });
    measure("UniProt lookup", proteins.len(), || {
        for protein in black_box(&proteins) {
            black_box((protein.accession(), protein.isoform()));
        }
    });
    for (label, contexts) in [
        ("Assay metadata", metadata),
        ("Assay conditions", conditions),
    ] {
        measure(label, contexts.len(), || {
            for (context, expected) in black_box(&contexts) {
                assert_eq!(black_box(context.validate()), *expected);
            }
        });
    }
    println!(
        "Protein identity: {} bytes",
        size_of::<ProteinId<'static>>()
    );
    layout::<f32>("Single-precision affinity");
    layout::<f64>("Double-precision affinity");
}
