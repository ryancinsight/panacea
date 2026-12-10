use eunomia::RealField;

#[derive(Clone, Copy, Debug)]
pub(crate) struct Normalized<T> {
    pub(crate) significand: T,
    pub(crate) exponent: i32,
}

impl<T: RealField> Normalized<T> {
    /// Represent a positive finite value as `significand * 2^exponent`.
    /// In the IEEE formats the significand is exact and lies in [1, 2).
    #[inline]
    pub(crate) fn positive(value: T) -> Option<Self> {
        let exponent = value.binary_exponent()?;
        Some(Self {
            significand: value.scale_binary(exponent.checked_neg()?),
            exponent,
        })
    }

    // A binary64 input power is in -1074..=1023. This model combines at
    // most a fixed number of them, so its powers and offsets fit in i32.
    #[inline]
    pub(crate) fn product(self, right: Self) -> Self {
        Self::normalize_near_one(
            self.significand * right.significand,
            self.exponent + right.exponent,
        )
    }

    #[inline]
    pub(crate) fn quotient(self, right: Self) -> Self {
        Self::normalize_near_one(
            self.significand / right.significand,
            self.exponent - right.exponent,
        )
    }

    #[inline]
    pub(crate) fn sum(self, right: Self) -> Self {
        let (left, right, exponent) = self.align(right);
        Self::normalize_near_one(left + right, exponent)
    }

    #[cfg(feature = "compartment-pk")]
    #[inline]
    pub(crate) fn difference(left: Option<Self>, right: Option<Self>) -> (bool, Option<Self>) {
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
    pub(crate) fn into_scalar(self) -> T {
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
