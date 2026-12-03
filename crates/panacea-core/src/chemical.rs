//! Borrowed chemical identifiers without normalization or allocation.

use core::num::NonZeroU64;

/// Syntactically validated chemical identifier, scoped to its registry.
///
/// Registry membership and chemical equivalence require external evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CompoundId<'a> {
    /// Positive PubChem compound identifier (CID).
    PubChem(NonZeroU64),
    /// ChEMBL molecule accession.
    Chembl(ChemblId<'a>),
    /// Full InChIKey, including stereochemical and protonation blocks.
    InchiKey(InchiKey<'a>),
}

/// Validated borrowed ChEMBL molecule accession syntax.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChemblId<'a>(&'a str);

impl<'a> ChemblId<'a> {
    /// Accept CHEMBL followed by a positive canonical decimal identifier.
    #[must_use]
    pub fn new(value: &'a str) -> Option<Self> {
        let digits = value.strip_prefix("CHEMBL")?;
        if digits.starts_with('0') || digits.parse::<NonZeroU64>().is_err() {
            return None;
        }
        if !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        Some(Self(value))
    }

    /// Original accession, without allocation.
    #[must_use]
    pub const fn as_str(self) -> &'a str {
        self.0
    }
}

/// Validated borrowed InChIKey syntax, not a verified molecular structure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InchiKey<'a>(&'a str);

impl<'a> InchiKey<'a> {
    /// Validate the 14-10-1 uppercase ASCII block layout.
    #[must_use]
    pub fn new(value: &'a str) -> Option<Self> {
        let bytes = value.as_bytes();
        if bytes.len() != 27 {
            return None;
        }
        for (index, byte) in bytes.iter().copied().enumerate() {
            if index == 14 || index == 25 {
                if byte != b'-' {
                    return None;
                }
            } else if !byte.is_ascii_uppercase() {
                return None;
            }
        }
        Some(Self(value))
    }

    /// Full key, preserving every block.
    #[must_use]
    pub const fn as_str(self) -> &'a str {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chembl_syntax() {
        assert_eq!(
            ChemblId::new("CHEMBL123").map(ChemblId::as_str),
            Some("CHEMBL123")
        );
        for invalid in [
            "",
            "CHEMBL",
            "CHEMBL0",
            "CHEMBL01",
            "CHEMBL+1",
            "chembl1",
            "CHEMBL1 ",
            "CHEMBL18446744073709551616",
        ] {
            assert!(ChemblId::new(invalid).is_none());
        }
    }

    #[test]
    fn full_key_distinguishes_stereochemistry_and_protonation() {
        let a = InchiKey::new("ABCDEFGHIJKLMN-ABCDEFGHIJ-A");
        let b = InchiKey::new("ABCDEFGHIJKLMN-ABCDEFGHIJ-B");
        let c = InchiKey::new("ABCDEFGHIJKLMN-ABCDEFGHIK-A");
        assert!(a.is_some() && b.is_some() && c.is_some());
        assert_ne!(a, b);
        assert_ne!(a, c);
        for invalid in [
            "",
            "ABCDEFGHIJKLMN",
            "ABCDEFGHIJKLMN_ABCDEFGHIJ-A",
            "ABCDEFGHIJKLMN-ABCDEFGHIJ-a",
            "ABCDEFGHIJKLMN-ABCDEFGHIJ-1",
            "ABCDEFGHIJKLMN-ABCDEFGHIJ-AA",
        ] {
            assert!(InchiKey::new(invalid).is_none());
        }
    }
}
