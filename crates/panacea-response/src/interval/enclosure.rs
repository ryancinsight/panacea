use eunomia::RealField;

/// Enclose one resolved Asclepius Hill prediction, using the forward
/// error analysis in docs/bounded-exposure.md. The exponent gap bounds
/// log-odds sensitivity in the small-effect tail without another log.
#[inline]
pub(super) fn endpoint<T: RealField>(p: T, maximum: T, midpoint: bool) -> [T; 2] {
    // Positive inputs rounded to zero already failed in Asclepius.
    if p == T::ZERO {
        return [p, p];
    }
    let quantum = quantum::<T>();
    if midpoint {
        // Division by two is exact except at odd subnormal lattice ties.
        // Doubling the rounded result identifies which neighbor is missing.
        let twice = p + p;
        return if twice > maximum {
            [p - quantum, p]
        } else if twice < maximum {
            [p, p + quantum]
        } else {
            [p, p]
        };
    }
    let depth = maximum.binary_exponent().expect("positive ceiling")
        - p.binary_exponent().expect("resolved effect");
    let relative = T::from_integer(16 + 8 * i64::from(depth)) * T::EPSILON;
    let radius = p.scalar_fmadd(relative, quantum * T::from_integer(8));
    [(p - radius).max(T::ZERO), (p + radius).min(maximum)]
}

/// Least positive subnormal q of a native binary IEEE format.
/// For precision p and maximum exponent E, MAX = 2^(E+1)(1 - 2^-p)
/// and q = epsilon * 2^(1-E). Thus 4 epsilon / MAX = q/(1 - 2^-p)
/// lies strictly between q and 1.5 q. One nearest rounding gives q.
/// The numerator is exact and all operands are format constants.
#[inline]
pub(crate) fn quantum<T: RealField>() -> T {
    let twice = T::EPSILON + T::EPSILON;
    (twice + twice) / T::max_value()
}

#[cfg(test)]
mod tests {
    use super::quantum;
    use tracing::info_span;

    #[test]
    fn native_lattice_steps_are_exact() {
        crate::trace::traced(|| {
            let expected =
                info_span!("arrange").in_scope(|| (f32::from_bits(1), f64::from_bits(1)));
            let (a, b) = info_span!("act").in_scope(|| (quantum::<f32>(), quantum::<f64>()));
            info_span!("assert").in_scope(|| {
                assert_eq!((a, b), expected);
                assert_eq!(((a + a).to_bits(), (b + b).to_bits()), (2, 2));
                assert_eq!(((a * 8.).to_bits(), (b * 8.).to_bits()), (8, 8));
            });
        });
    }
}
