use super::{Effects, quantum};
use eunomia::RealField;

/// Greatest representable value no larger than x-y for x,y in [0,1].
/// FastTwoSum places the larger magnitude first, recovering the exact
/// residual under round-to-nearest and gradual underflow. A negative
/// residual alone requires moving down one lattice spacing.
#[inline]
pub(crate) fn down<T: RealField>(x: T, y: T) -> T {
    let d = x - y;
    let residual = if x >= y { (x - d) - y } else { x - (d + y) };
    if residual >= T::ZERO {
        return d;
    }
    // Zero and subnormal differences are exact. A positive binade
    // boundary has half the usual spacing on its lower side.
    let mut e = d.binary_exponent().expect("inexact difference is normal");
    if d > T::ZERO && d == T::ONE.scale_binary(e) {
        e -= 1;
    }
    d - T::EPSILON.scale_binary(e).max(quantum::<T>())
}

impl<T: RealField> Effects<T> {
    /// Subtraction is increasing in the destination and decreasing in
    /// the origin. Negation turns a lower rounding into an upper rounding.
    #[inline]
    pub(crate) fn change_to(self, end: Self) -> [T; 2] {
        [down(end.lower, self.upper), -down(self.lower, end.upper)]
    }
}

#[cfg(test)]
mod tests {
    use super::down;
    use crate::trace;
    use tracing::info_span;

    #[test]
    fn exact_and_halfway_differences_in_both_directions() {
        trace::traced(|| {
            let (half, tie) = info_span!("arrange").in_scope(|| (0.5_f64, f64::EPSILON / 8.));
            let rounded = info_span!("act").in_scope(|| {
                [
                    down(half, tie),
                    down(tie, half),
                    down(half, half.next_down()),
                ]
            });
            info_span!("assert").in_scope(|| {
                assert_eq!(rounded, [half.next_down(), -half, tie + tie]);
                let half = 0.5_f32;
                let tie = f32::EPSILON / 8.;
                assert_eq!(down(half, tie), half.next_down());
                assert_eq!(down(tie, half), -half);
                assert_eq!(down(half, half.next_down()), tie + tie);
                assert_eq!(down(half, tie * 3.), half.next_down().next_down());
                assert_eq!(down(tie * 3., half), -half.next_down());
                assert_eq!(
                    down(f32::MIN_POSITIVE, f32::MIN_POSITIVE.next_down()),
                    f32::from_bits(1)
                );
            });
        });
    }
}
