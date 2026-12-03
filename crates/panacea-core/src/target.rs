//! Registry-scoped molecular target identities.

use core::num::{NonZeroU32, NonZeroU64};

/// NCBI taxonomy identifier, distinct from a gene identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TaxonId(pub NonZeroU32);

/// NCBI Gene identifier, not a protein or isoform identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GeneId(pub NonZeroU64);

/// UniProtKB accession with an optional explicit isoform suffix.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ProteinId<'a> {
    accession: &'a str,
    isoform: Option<NonZeroU32>,
}

impl<'a> ProteinId<'a> {
    /// Parse UniProtKB accession syntax and an optional positive isoform number.
    ///
    /// This does not verify existence, primary accession status or taxonomy.
    #[must_use]
    pub fn new(value: &'a str) -> Option<Self> {
        let (accession, isoform) = match value.split_once('-') {
            Some((accession, suffix)) => {
                if suffix.starts_with('0') || !suffix.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                (accession, Some(suffix.parse().ok()?))
            }
            None => (value, None),
        };
        if !valid_accession(accession.as_bytes()) {
            return None;
        }
        Some(Self { accession, isoform })
    }

    /// Base accession without the isoform suffix.
    #[must_use]
    pub const fn accession(self) -> &'a str {
        self.accession
    }

    /// Explicit isoform, if specified; absence is not assumed to be isoform 1.
    #[must_use]
    pub const fn isoform(self) -> Option<NonZeroU32> {
        self.isoform
    }
}

fn valid_accession(bytes: &[u8]) -> bool {
    if !matches!(bytes.len(), 6 | 10)
        || !bytes[0].is_ascii_uppercase()
        || !bytes[1].is_ascii_digit()
    {
        return false;
    }
    let alnum = |byte: u8| byte.is_ascii_uppercase() || byte.is_ascii_digit();
    if matches!(bytes[0], b'O' | b'P' | b'Q') {
        return bytes.len() == 6
            && bytes[2..5].iter().copied().all(alnum)
            && bytes[5].is_ascii_digit();
    }
    // The checked accession lengths leave exactly one or two four-byte groups.
    let (groups, _) = bytes[2..].as_chunks::<4>();
    groups.iter().all(|block| {
        block[0].is_ascii_uppercase()
            && alnum(block[1])
            && alnum(block[2])
            && block[3].is_ascii_digit()
    })
}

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
    fn accession_grammar() {
        for valid in ["P12345", "A2BC19", "A0A023GPI8", "P04150-2"] {
            assert!(ProteinId::new(valid).is_some());
        }
        for invalid in [
            "",
            "p12345",
            "P1234A",
            "A21234",
            "P12345AB12",
            "A0A0231PI8",
            "P12345-",
            "P12345-0",
            "P12345-01",
            "P12345-+1",
            "P12345-1-2",
            "P12345-4294967296",
            "P12345 ",
        ] {
            assert!(ProteinId::new(invalid).is_none(), "{invalid}");
        }
    }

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
