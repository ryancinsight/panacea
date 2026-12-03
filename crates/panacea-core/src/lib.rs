//! Pharmacological evidence contracts and analytical reference models.
#![no_std]
#![forbid(unsafe_code)]

mod affinity;
pub use affinity::{Affinity, EvidenceKind, Measure};

mod chemical;
pub use chemical::{ChemblId, CompoundId, InchiKey};

pub mod pk;
