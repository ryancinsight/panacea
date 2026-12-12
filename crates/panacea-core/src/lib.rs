//! Pharmacological evidence contracts and analytical reference models.
#![no_std]
#![forbid(unsafe_code)]

#[cfg(feature = "chembl")]
extern crate std;

mod affinity;
pub use affinity::{Affinity, AffinityError, EvidenceKind, Measure};

mod assay;
pub use assay::{
    AssayConditions, AssayContext, AssayError, AssayMethod, AssayReagent, BindingSite,
    InhibitionMode, Ph, ProteinConformation,
};

pub mod binding;

#[cfg(feature = "chembl")]
pub mod chembl;

mod chemical;
pub use chemical::{ChemblId, CompoundId, InchiKey};

pub mod enzyme;

mod evidence;
pub use evidence::{ConcentrationEstimate, ConcentrationUncertainty, EstimateError, LimitRelation};

pub mod inhibition;

mod numeric;

#[cfg(feature = "pharmacodynamics")]
pub mod pd;

pub mod pk;

mod target;
pub use target::{ComplexId, GeneId, ProteinId, ProteinTarget, TargetId, TaxonId};

pub mod transport;

mod validation;
