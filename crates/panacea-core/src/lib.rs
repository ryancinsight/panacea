//! Pharmacological evidence contracts and analytical reference models.
#![no_std]
#![forbid(unsafe_code)]

mod affinity;
pub use affinity::{Affinity, EvidenceKind, Measure};

mod assay;
pub use assay::{
    AssayConditions, AssayContext, AssayError, AssayMethod, AssayReagent, BindingSite,
    InhibitionMode, Ph, ProteinConformation,
};

mod chemical;
pub use chemical::{ChemblId, CompoundId, InchiKey};

pub mod pk;

mod target;
pub use target::{ComplexId, GeneId, ProteinId, ProteinTarget, TargetId, TaxonId};
