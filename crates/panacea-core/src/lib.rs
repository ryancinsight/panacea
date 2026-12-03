//! Pharmacological evidence contracts.
#![no_std]
#![forbid(unsafe_code)]

mod affinity;
pub use affinity::{Affinity, EvidenceKind, Measure};

mod chemical;
pub use chemical::{ChemblId, CompoundId, InchiKey};
