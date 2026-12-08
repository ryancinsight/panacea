use core::{num::NonZeroU64, str::FromStr};

use eunomia::RealField;

#[inline]
pub(crate) fn finite_nonnegative<T: RealField>(value: T) -> bool {
    value.is_finite() && value >= T::ZERO
}

#[inline]
pub(crate) fn finite_positive<T: RealField>(value: T) -> bool {
    value.is_finite() && value > T::ZERO
}

/// Validate a dimensionless fraction before using it to scale a quantity.
#[cfg(feature = "compartment-pk")]
#[inline]
pub(crate) fn finite_unit_interval<T: RealField>(value: T) -> bool {
    finite_nonnegative(value) && value <= T::ONE
}

/// Scan only until the first non-whitespace character.
#[inline]
pub(crate) fn has_text(value: &str) -> bool {
    // ASCII is a single byte in UTF-8. In particular, use char's whitespace
    // classification for vertical tab as well as the ASCII whitespace set.
    if let Some(&first) = value.as_bytes().first()
        && first.is_ascii()
        && !char::from(first).is_whitespace()
    {
        return true;
    }
    value.chars().any(|character| !character.is_whitespace())
}

/// The caller uses a native unsigned nonzero type. Its parser checks digits and
/// overflow. The leading digit guard excludes the parser's optional plus sign and
/// leading zeroes.
#[inline]
pub(crate) fn parse_positive_decimal<T: FromStr>(digits: &str) -> Option<T> {
    match digits.as_bytes().first() {
        Some(b'1'..=b'9') => digits.parse().ok(),
        _ => None,
    }
}

#[inline]
pub(crate) fn parse_chembl_accession(value: &str) -> Option<NonZeroU64> {
    parse_positive_decimal(value.strip_prefix("CHEMBL")?)
}
