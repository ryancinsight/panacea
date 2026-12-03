use std::num::{NonZeroU32, NonZeroU64};

use aequitas::systems::si::quantities::MolarConcentration;
use eunomia::RealField;
use panacea_core::{
    Affinity, AssayContext, CompoundId, ConcentrationEstimate, EvidenceKind, Measure, ProteinId,
    ProteinTarget, TargetId, TaxonId,
};
use tracing_subscriber::fmt::format::FmtSpan;

pub fn traced(test: impl FnOnce()) {
    let subscriber = tracing_subscriber::fmt()
        .with_test_writer()
        .with_span_events(FmtSpan::FULL)
        .finish();
    tracing::subscriber::with_default(subscriber, test);
}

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
