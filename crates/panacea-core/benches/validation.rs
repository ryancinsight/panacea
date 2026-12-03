use std::{hint::black_box, mem::size_of, time::Instant};

use panacea_core::{Affinity, AssayConditions, AssayContext, AssayMethod, ChemblId, ProteinId};

fn measure(label: &str, inputs: usize, mut batch: impl FnMut()) {
    const BATCHES: usize = 250_000;
    let mut trials = [0.0; 9];
    for trial in &mut trials {
        let start = Instant::now();
        for _ in 0..BATCHES {
            batch();
        }
        *trial = start.elapsed().as_nanos() as f64 / (BATCHES * inputs) as f64;
    }
    trials.sort_by(f64::total_cmp);
    println!(
        "{label}: {:.2} ns/item (median of {} trials)",
        trials[4],
        trials.len()
    );
}

fn main() {
    let chembl = [
        "CHEMBL1",
        "CHEMBL123456",
        "CHEMBL18446744073709551615",
        "CHEMBL18446744073709551616",
        "CHEMBL+1",
        "CHEMBL100000X",
    ];
    let proteins = [
        "P12345",
        "A0A023GPI8",
        "P04150-2",
        "P04150-4294967295",
        "P04150-01",
        "P04150-4294967296",
    ];
    let assays: [AssayContext<'_, f64>; 3] = [
        AssayContext {
            method: Some(AssayMethod::Reported("fluorescence binding")),
            protocol: Some("protocol"),
            conditions: AssayConditions {
                measurement_notes: Some("calibrated response"),
                ..AssayConditions::default()
            },
        },
        AssayContext {
            method: None,
            protocol: Some("\u{2003} report"),
            conditions: AssayConditions::default(),
        },
        AssayContext {
            method: Some(AssayMethod::EnzymeActivity),
            protocol: Some("\u{2003} \t"),
            conditions: AssayConditions::default(),
        },
    ];
    measure("ChEMBL accession", chembl.len(), || {
        for value in black_box(&chembl) {
            black_box(ChemblId::new(value));
        }
    });
    measure("UniProt accession", proteins.len(), || {
        for value in black_box(&proteins) {
            black_box(ProteinId::new(value));
        }
    });
    measure("Assay metadata", assays.len(), || {
        for value in black_box(&assays) {
            let _ = black_box(value.validate());
        }
    });
    println!(
        "Double-precision affinity record: {} bytes inline, {} bytes shared",
        size_of::<Affinity<'static>>(),
        size_of::<Affinity<'static, f64, &AssayContext<'static, f64>>>(),
    );
    println!(
        "Single-precision affinity record: {} bytes inline, {} bytes shared",
        size_of::<Affinity<'static, f32>>(),
        size_of::<Affinity<'static, f32, &AssayContext<'static, f32>>>(),
    );
    println!(
        "Shared assay context: {} bytes for single, {} bytes for double precision",
        size_of::<AssayContext<'static, f32>>(),
        size_of::<AssayContext<'static, f64>>(),
    );
}
