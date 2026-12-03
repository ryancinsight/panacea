use core::str::FromStr;

use eunomia::RealField;

#[inline]
pub(crate) fn finite_nonnegative<T: RealField>(value: T) -> bool {
    value.is_finite() && value >= T::ZERO
}

#[inline]
pub(crate) fn finite_positive<T: RealField>(value: T) -> bool {
    value.is_finite() && value > T::ZERO
}

/// Scan only until the first non-whitespace character.
#[inline]
pub(crate) fn has_text(value: &str) -> bool {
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
