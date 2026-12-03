//! Recover remaining amount and concentration when an intermediate underflows.

use eunomia::RealField;

// The high part is exactly representable in binary32 and binary64. The
// low part is the rounded value of ln(2) minus that exact high part.
const LN_2_HI: f64 = 0.693_145_751_953_125;
const LN_2_LO: f64 = 1.428_606_820_309_417_3e-6;

#[cold]
#[inline(never)]
pub(super) fn remaining_and_concentration<T: RealField>(
    a: T,
    v: T,
    x: T,
    product_error: T,
) -> (T, T) {
    // Write exp(-k*t) as exp(n*ln(2) - k*t) * 2^-n and subtract the
    // supplied low part of the rate-time product during reduction.
    let count = (x * T::from_f64(core::f64::consts::LOG2_E)).to_f64() as i32;
    let n = T::from_integer(i64::from(count));
    let residual = n.scalar_fmadd(T::from_f64(LN_2_HI), -x);
    let fraction = n
        .scalar_fmadd(T::from_f64(LN_2_LO), residual - product_error)
        .exp();

    let amount_exponent = a.binary_exponent().expect("positive finite amount");
    let volume_exponent = v.binary_exponent().expect("positive finite volume");
    let amount = a.scale_binary(-amount_exponent) * fraction;
    let volume = v.scale_binary(-volume_exponent);
    let exponent = amount_exponent - count;
    // Normalize the amount and volume before division so rounding of a
    // subnormal remaining amount cannot propagate into concentration.
    (
        amount.scale_binary(exponent),
        (amount / volume).scale_binary(exponent - volume_exponent),
    )
}
