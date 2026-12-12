use eunomia::RealField;

use super::Normalized;

/// The scaled terms of `V C / (C + K)` for positive capacity and half-saturation.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SaturatingFlux<T: RealField> {
    capacity: Normalized<T>,
    half_saturation: Normalized<T>,
}

impl<T: RealField> SaturatingFlux<T> {
    #[inline]
    pub(crate) fn new(capacity: Normalized<T>, half_saturation: Normalized<T>) -> Self {
        Self {
            capacity,
            half_saturation,
        }
    }

    /// Separate significands and powers of two so the numerator and denominator
    /// can exceed the native scalar range while their quotient stays representable.
    #[inline]
    pub(crate) fn at(self, concentration: Normalized<T>) -> Normalized<T> {
        self.capacity
            .product(concentration)
            .quotient(concentration.sum(self.half_saturation))
    }

    /// Enforce the exact upper bound before converting or scaling the result.
    #[inline]
    pub(crate) fn bounded_at(self, concentration: Normalized<T>) -> Normalized<T> {
        let rate = self.at(concentration);
        if (rate.exponent, rate.significand) > (self.capacity.exponent, self.capacity.significand) {
            self.capacity
        } else {
            rate
        }
    }
}
