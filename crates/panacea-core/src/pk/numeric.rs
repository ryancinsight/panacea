//! Shared native-lattice helpers for positive PK quantities.

use eunomia::RealField;

#[cfg(feature = "compartment-pk")]
use crate::numeric::Normalized;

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

/// Project a nonnegative amount with a fraction in [0, 1] and positive volume.
#[cfg(feature = "compartment-pk")]
#[inline]
pub(super) fn fractional_concentration<T: RealField>(
    amount: T,
    fraction: T,
    volume: T,
) -> Option<T> {
    let unbound = fraction * amount;
    // A positive subnormal product can lose information before division.
    let concentration =
        if unbound >= normal_floor::<T>() || fraction == T::ZERO || amount == T::ZERO {
            unbound / volume
        } else {
            ScaledProduct::positive(fraction, amount)?.divided_by(volume)?
        };
    concentration.is_finite().then_some(concentration)
}

#[cfg(feature = "compartment-pk")]
#[inline]
pub(super) fn scaled_concentration<T: RealField>(
    amount: T,
    fraction: T,
    volume: T,
) -> Option<Normalized<T>> {
    Some(
        Normalized::positive(fraction)?
            .product(Normalized::positive(amount)?)
            .quotient(Normalized::positive(volume)?),
    )
}
