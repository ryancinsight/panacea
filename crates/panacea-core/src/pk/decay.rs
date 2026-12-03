//! Complementary decay fractions for a finite positive rate-time product.

use eunomia::RealField;

/// Recover the discarded low part by fused subtraction in the native scalar.
#[inline]
pub(super) fn product_error<T: RealField>(rate: T, time: T, product: T) -> T {
    rate.scalar_fmadd(time, -product)
}

/// Evaluate the smaller fraction directly and recover the other by subtraction.
///
/// Below ln(2), rounding the product contributes less than one unit roundoff
/// to either fraction. If `u` is unit roundoff, the relative sensitivity to
/// a product perturbed by `u*x` is `x` for decay and `x/expm1(x) <= 1`
/// for loss. The scaled path still uses the residual below ln(2) because it
/// may round a subnormal result on a different lattice.
///
/// Above ln(2), Taylor expansion over the product residual `e` gives
/// `exp(-x - e) = exp(-x) (1 - e + O(e²))`. The relative remainder is
/// bounded by `exp(abs(e)) * e² / 2`. Where decay is normal, binary32
/// has `abs(e) <= 2^-18` and binary64 has `abs(e) <= 2^-44`. Rounding
/// the correction multiplication contributes at most one unit roundoff
/// of the correction itself. The complement has magnitude near or above
/// one half, so subtraction avoids cancellation.
#[inline]
pub(super) fn fractions<T: RealField>(rate: T, time: T, x: T) -> (T, T, Option<T>) {
    if x < T::from_f64(core::f64::consts::LN_2) {
        let loss = -(-x).exp_m1();
        (T::ONE - loss, loss, None)
    } else {
        let error = product_error(rate, time, x);
        let decay = (-x).exp();
        let decay = decay - error * decay;
        (decay, T::ONE - decay, Some(error))
    }
}
