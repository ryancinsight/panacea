use core::{
    fmt,
    hash::{Hash, Hasher},
    num::NonZeroU32,
    str,
};

use crate::validation::parse_positive_decimal;

/// UniProtKB accession with an optional explicit isoform suffix.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct ProteinId<'a>(Accession<'a>);

// Both grammar branches have fixed widths. The discriminator supplies the
// length, so each variant can hold a thin reference and the parsed suffix.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Accession<'a> {
    Short(&'a [u8; 6], Option<NonZeroU32>),
    Long(&'a [u8; 10], Option<NonZeroU32>),
}

impl<'a> ProteinId<'a> {
    /// Parse UniProtKB accession syntax and an optional positive isoform number.
    ///
    /// This does not verify existence, primary accession status or taxonomy.
    #[must_use]
    #[inline]
    pub fn new(value: &'a str) -> Option<Self> {
        let input = value.as_bytes();
        // The only legal separators follow a six- or ten-byte accession.
        // A hyphen at either index is itself an ASCII character boundary.
        let (bytes, isoform) = if input.get(6) == Some(&b'-') {
            (&input[..6], Some(parse_positive_decimal(&value[7..])?))
        } else if input.get(10) == Some(&b'-') {
            (&input[..10], Some(parse_positive_decimal(&value[11..])?))
        } else {
            (input, None)
        };
        if !valid_accession(bytes) {
            return None;
        }
        if let Some(short) = bytes.as_array() {
            Some(Self(Accession::Short(short, isoform)))
        } else {
            bytes
                .as_array()
                .map(|long| Self(Accession::Long(long, isoform)))
        }
    }

    /// Base accession without the isoform suffix.
    #[must_use]
    #[inline]
    pub const fn accession(self) -> &'a str {
        match self.0 {
            Accession::Short(accession, _) => accession_text(accession),
            Accession::Long(accession, _) => accession_text(accession),
        }
    }

    /// Explicit isoform, if specified; absence is not assumed to be isoform 1.
    #[must_use]
    #[inline]
    pub const fn isoform(self) -> Option<NonZeroU32> {
        match self.0 {
            Accession::Short(_, isoform) | Accession::Long(_, isoform) => isoform,
        }
    }
}

impl fmt::Debug for ProteinId<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProteinId")
            .field("accession", &self.accession())
            .field("isoform", &self.isoform())
            .finish()
    }
}

impl Hash for ProteinId<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // Preserve the established field-wise hash across private layouts.
        self.accession().hash(state);
        self.isoform().hash(state);
    }
}

#[inline]
const fn accession_text<const N: usize>(accession: &[u8; N]) -> &str {
    match str::from_utf8(accession) {
        Ok(text) => text,
        Err(_) => unreachable!(),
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
}
