use crate::interval::{Effects, quantum};
use asclepius::{
    BiologicalResponse, Probability, ResponseError, response::composition::IndependentInsults,
};
use eunomia::RealField;

/// The pinned Asclepius strategy folds pairs left to right, preserving
/// a singleton exactly. Folding two at a time lets each intermediate
/// rounding error enter the enclosure without allocating an agent array.
#[inline]
pub(crate) fn union<T: RealField>(a: T, b: T) -> Result<T, ResponseError<T>> {
    IndependentInsults::<2>
        .evaluate(&[Probability::new(a)?, Probability::new(b)?])
        .map(Probability::get)
}

/// For h=max(a,b), l=min(a,b), rounding 1-h affects the fused
/// result by at most epsilon*l/2. The FMA rounds once, and the
/// native result is at least h. Reserve another rounding for the
/// outward step and two lattice units for subnormal arithmetic.
#[inline]
fn radius<T: RealField>(a: T, b: T, p: T) -> T {
    if a == T::ZERO || b == T::ZERO || a == T::ONE || b == T::ONE {
        return T::ZERO;
    }
    let unit = quantum::<T>();
    p.scalar_fmadd(T::EPSILON + T::EPSILON, unit + unit)
}

impl<T: RealField> Effects<T> {
    #[inline]
    pub(crate) fn combine(self, other: Self) -> Result<Self, ResponseError<T>> {
        let lower = union(self.lower, other.lower)?;
        let upper = union(self.upper, other.upper)?;
        // Each exact union dominates both marginals. Saturation only
        // follows from a unit input, not from a result rounded to one.
        let lower = (lower - radius(self.lower, other.lower, lower))
            .max(self.lower)
            .max(other.lower);
        let upper = (upper + radius(self.upper, other.upper, upper)).min(T::ONE);
        let [a, b] = self.corners;
        let [c, d] = other.corners;
        let first = union(a, c)?;
        let last = if a == b && c == d {
            first
        } else {
            union(b, d)?
        };
        Ok(Self {
            corners: [first, last],
            lower,
            upper,
        })
    }
}
