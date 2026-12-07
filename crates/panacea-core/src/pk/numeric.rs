//! Shared native-lattice helpers for positive PK quantities.

use eunomia::RealField;

#[derive(Clone, Copy)]
pub(super) struct Normalized<T> {
    pub(super) significand: T,
    pub(super) exponent: i32,
}

impl<T: RealField> Normalized<T> {
    /// Represent a positive finite value as `significand * 2^exponent`.
    /// In the IEEE formats the significand is exact and lies in [1, 2).
    #[inline]
    pub(super) fn positive(value: T) -> Option<Self> {
        let exponent = value.binary_exponent()?;
        Some(Self {
            significand: value.scale_binary(exponent.checked_neg()?),
            exponent,
        })
    }
}

/// A product kept on the native scalar lattice until the denominator is known.
#[cfg(feature = "compartment-pk")]
pub(super) struct ScaledProduct<T> {
    significand: T,
    exponent: i32,
}

#[cfg(feature = "compartment-pk")]
impl<T: RealField> ScaledProduct<T> {
    #[inline]
    pub(super) fn positive(left: T, right: T) -> Option<Self> {
        let left = Normalized::positive(left)?;
        let right = Normalized::positive(right)?;
        Some(Self {
            significand: left.significand * right.significand,
            exponent: left.exponent.checked_add(right.exponent)?,
        })
    }

    #[inline]
    pub(super) fn divided_by(&self, denominator: T) -> Option<T> {
        let denominator = Normalized::positive(denominator)?;
        let exponent = self.exponent.checked_sub(denominator.exponent)?;
        Some((self.significand / denominator.significand).scale_binary(exponent))
    }
}

/// A value in the first normal binade for the supported IEEE formats.
#[inline]
pub(super) fn normal_floor<T: RealField>() -> T {
    let two = T::ONE + T::ONE;
    (two * two) / T::max_value()
}
