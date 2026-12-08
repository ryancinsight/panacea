//! Shared native-lattice helpers for positive PK quantities.

use eunomia::RealField;

#[derive(Clone, Copy, Debug)]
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

#[cfg(feature = "compartment-pk")]
impl<T: RealField> Normalized<T> {
    // A binary64 input power is in -1074..=1023. This model combines at
    // most a fixed number of them, so its powers and offsets fit in i32.
    #[inline]
    pub(super) fn product(self, right: Self) -> Self {
        Self::normalize_near_one(
            self.significand * right.significand,
            self.exponent + right.exponent,
        )
    }

    #[inline]
    pub(super) fn quotient(self, right: Self) -> Self {
        Self::normalize_near_one(
            self.significand / right.significand,
            self.exponent - right.exponent,
        )
    }

    #[inline]
    pub(super) fn sum(self, right: Self) -> Self {
        let (left, right, exponent) = self.align(right);
        Self::normalize_near_one(left + right, exponent)
    }

    #[inline]
    pub(super) fn difference(left: Option<Self>, right: Option<Self>) -> (bool, Option<Self>) {
        match (left, right) {
            (Some(left), Some(right)) => {
                let (left, right, exponent) = left.align(right);
                let difference = left - right;
                let magnitude = Self::positive(difference.abs()).map(|mut value| {
                    value.exponent += exponent;
                    value
                });
                (difference < T::ZERO, magnitude)
            }
            (None, right) => (right.is_some(), right),
            (left, None) => (false, left),
        }
    }

    #[inline]
    pub(super) fn into_scalar(self) -> T {
        self.significand.scale_binary(self.exponent)
    }

    #[inline]
    fn align(self, right: Self) -> (T, T, i32) {
        match self.exponent.cmp(&right.exponent) {
            core::cmp::Ordering::Equal => (self.significand, right.significand, self.exponent),
            core::cmp::Ordering::Greater => (
                self.significand,
                right
                    .significand
                    .scale_binary(right.exponent - self.exponent),
                self.exponent,
            ),
            core::cmp::Ordering::Less => (
                self.significand
                    .scale_binary(self.exponent - right.exponent),
                right.significand,
                right.exponent,
            ),
        }
    }

    #[inline]
    fn normalize_near_one(significand: T, exponent: i32) -> Self {
        let two = T::ONE + T::ONE;
        // Rounding an aligned sum can yield exactly four, requiring two shifts.
        if significand >= two * two {
            Self {
                significand: significand / (two * two),
                exponent: exponent + 2,
            }
        } else if significand >= two {
            Self {
                significand: significand / two,
                exponent: exponent + 1,
            }
        } else if significand < T::ONE {
            Self {
                significand: significand * two,
                exponent: exponent - 1,
            }
        } else {
            Self {
                significand,
                exponent,
            }
        }
    }
}
