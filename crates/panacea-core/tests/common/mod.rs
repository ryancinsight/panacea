use std::num::{NonZeroU32, NonZeroU64};

use aequitas::systems::si::quantities::MolarConcentration;
use eunomia::RealField;
use panacea_core::{
    Affinity, AssayContext, CompoundId, ConcentrationEstimate, EvidenceKind, Measure, ProteinId,
    ProteinTarget, TargetId, TaxonId,
};
mod trace;

pub use trace::traced;

pub fn affinity_fixture<T: RealField>(assay: AssayContext<'_, T>) -> Affinity<'_, T> {
    Affinity {
        measure: Measure::Ic50,
        concentration: ConcentrationEstimate::point(MolarConcentration::from_base(T::ONE)),
        compound: CompoundId::PubChem(NonZeroU64::MIN),
        target: TargetId::Protein(ProteinTarget {
            protein: ProteinId::new("P12345").unwrap(),
            taxon: TaxonId(NonZeroU32::new(9606).unwrap()),
        }),
        assay,
        source: "synthetic fixture",
        evidence: EvidenceKind::Assumed,
    }
}
