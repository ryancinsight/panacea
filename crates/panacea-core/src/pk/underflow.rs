//! Exact dyadic evaluation at the rate-time underflow boundary.

use eunomia::RealField;

/// Recover the exact lattice coordinates of a positive finite IEEE input.
#[derive(Clone, Copy)]
struct Dyadic {
    significand: u64,
    exponent: i32,
}

impl Dyadic {
    fn from_scalar<T: RealField>(value: T, fraction_bits: i32) -> Self {
        let leading = value.binary_exponent().expect("positive finite input");
        let exponent = leading - fraction_bits;
        // Scaling is exact. The result is an integer with at most 53 bits,
        // represented exactly in binary64 before conversion to its integer
        // encoding. No real-domain operation uses the wider float.
        let significand = value.scale_binary(-exponent).to_f64() as u64;
        Self {
            significand,
            exponent,
        }
    }
}

/// The exact product of three significands, in little-endian words.
/// Three binary64 significands require at most 159 bits.
struct Product([u64; 3]);

impl Product {
    const WORD_BITS: u32 = u64::BITS;

    fn new(a: u64, b: u64, c: u64) -> Self {
        let pair = u128::from(a) * u128::from(b);
        let c = u128::from(c);
        let low = u128::from(pair as u64) * c;
        let high = (pair >> Self::WORD_BITS) * c + (low >> Self::WORD_BITS);
        Self([low as u64, high as u64, (high >> Self::WORD_BITS) as u64])
    }

    fn bit_len(&self) -> u32 {
        let index = self
            .0
            .iter()
            .rposition(|&word| word != 0)
            .expect("positive significand product");
        let preceding = index as u32 * Self::WORD_BITS;
        preceding + Self::WORD_BITS - self.0[index].leading_zeros()
    }

    /// Round to nearest with exact midpoints rounded to the lower neighbor.
    /// The requested shift leaves at most one scalar significand.
    fn round_from_below(&self, shift: u32) -> u64 {
        if shift >= 3 * Self::WORD_BITS {
            return 0;
        }
        let word = (shift / Self::WORD_BITS) as usize;
        let offset = shift % Self::WORD_BITS;
        let mut retained = self.0[word] >> offset;
        if offset != 0 {
            let next = self.0.get(word + 1).copied().unwrap_or(0);
            retained |= next << (Self::WORD_BITS - offset);
        }
        if shift == 0 {
            return retained;
        }
        let guard = shift - 1;
        let word = (guard / Self::WORD_BITS) as usize;
        let mask = 1_u64 << (guard % Self::WORD_BITS);
        let above_midpoint = self.0[word] & mask != 0
            && ((self.0[word] & (mask - 1)) != 0 || self.0[..word].iter().any(|&bits| bits != 0));
        retained + u64::from(above_midpoint)
    }
}

/// Evaluate the positive rate-time underflow regime in the scalar's own lattice.
///
/// For x = k·t, the eliminated amount is a·(x − d) with 0 < d < x²/2.
/// The exact linear product has at most 3p significand bits. Below the
/// normal rate-time floor the relative decrement is smaller than the
/// nonzero distance to any relevant rounding midpoint. It only changes
/// rounding when the dyadic linear product equals the midpoint.
#[cold]
#[inline(never)]
pub(super) fn amounts<T: RealField>(a: T, k: T, t: T, volume: T, floor: T) -> (T, T, T) {
    let fraction_bits = -T::EPSILON.binary_exponent().expect("IEEE epsilon");
    let min_normal_exponent = floor.binary_exponent().expect("positive normal floor");
    let quantum = min_normal_exponent - fraction_bits;
    let amount = Dyadic::from_scalar(a, fraction_bits);
    let rate = Dyadic::from_scalar(k, fraction_bits);
    let time = Dyadic::from_scalar(t, fraction_bits);

    let product = Product::new(amount.significand, rate.significand, time.significand);
    let exponent = amount.exponent + rate.exponent + time.exponent;
    let precision_shift = product.bit_len() as i32 - (fraction_bits + 1);
    let shift = precision_shift.max(quantum - exponent).max(0);
    let significand = product.round_from_below(shift as u32);
    let eliminated = encode::<T>(significand, exponent + shift);

    let ratio = a / volume;
    let normal_minimum = T::ONE.scale_binary(min_normal_exponent);
    let concentration = if ratio > T::ZERO && ratio <= normal_minimum {
        let divisor = Dyadic::from_scalar(volume, fraction_bits);
        round_subnormal_quotient::<T>(amount, divisor, quantum)
    } else {
        ratio
    };
    (a, eliminated, concentration)
}

/// Round a positive quotient whose rounded value is at most the smallest
/// normal. Strict decay takes exact midpoint quotients to the lower neighbor.
fn round_subnormal_quotient<T: RealField>(amount: Dyadic, divisor: Dyadic, quantum: i32) -> T {
    let scale = amount.exponent - divisor.exponent - quantum;
    let mut numerator = u128::from(amount.significand);
    let mut denominator = u128::from(divisor.significand);
    // This nonzero rounded quotient lies in the first binade. The exact
    // value in units of δ lies in (1/2, 2^(p-1)+1/2].
    // The ratio of normalized significands is in (1/2, 2), so the shifts
    // below have magnitude at most p and both integers fit within 2p bits.
    if scale >= 0 {
        numerator <<= scale;
    } else {
        denominator <<= -scale;
    }
    let retained = numerator / denominator;
    let remainder = numerator % denominator;
    let rounded = retained + u128::from(remainder > denominator - remainder);
    encode::<T>(rounded as u64, quantum)
}

fn encode<T: RealField>(significand: u64, exponent: i32) -> T {
    // The rounded significand fits the working precision, including a carry
    // of exactly 2^p. Its binary64 encoding and conversion to T are exact.
    T::from_f64(significand as f64).scale_binary(exponent)
}
