//! Registry-scoped molecular target identities.

use core::num::{NonZeroU32, NonZeroU64};

mod protein;

pub use protein::ProteinId;

/// NCBI taxonomy identifier, distinct from a gene identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TaxonId(pub NonZeroU32);

/// NCBI Gene identifier, not a protein or isoform identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GeneId(pub NonZeroU64);

/// A protein target in an explicitly identified organism.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ProteinTarget<'a> {
    /// Protein accession and optional isoform.
    pub protein: ProteinId<'a>,
    /// Organism of the assayed protein, not necessarily the host expression cell.
    pub taxon: TaxonId,
}

/// Molecular target; a gene identifier alone is not evidence of protein binding.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TargetId<'a> {
    /// Individual protein with explicitly scoped taxonomy.
    Protein(ProteinTarget<'a>),
    /// Registry-identified protein complex (Complex Portal accession).
    Complex(ComplexId, TaxonId),
}

/// Numeric part of a Complex Portal CPX accession.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ComplexId(pub NonZeroU64);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isoform_and_taxonomy_are_identity_components() {
        let a = ProteinId::new("P04150").expect("valid fixture");
        let b = ProteinId::new("P04150-1").expect("valid fixture");
        let c = ProteinId::new("P04150-2").expect("valid fixture");
        assert_ne!(a, b);
        assert_ne!(b, c);
        assert_eq!(c.accession(), "P04150");
        assert_eq!(c.isoform().map(NonZeroU32::get), Some(2));
        let human = ProteinTarget {
            protein: a,
            taxon: TaxonId(NonZeroU32::new(9606).expect("positive")),
        };
        let mouse = ProteinTarget {
            protein: a,
            taxon: TaxonId(NonZeroU32::new(10090).expect("positive")),
        };
        assert_ne!(human, mouse);
    }
}
