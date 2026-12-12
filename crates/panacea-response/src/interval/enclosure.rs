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
    let radius = p.scalar_fmadd(relative, quantum.scale_binary(3));
    [(p - radius).max(T::ZERO), (p + radius).min(maximum)]
}

/// Least positive subnormal for the native IEEE format.
#[inline]
pub(crate) fn quantum<T: RealField>() -> T {
    let largest = T::max_value()
        .binary_exponent()
        .expect("finite IEEE maximum");
    T::EPSILON.scale_binary(1 - largest)
}
