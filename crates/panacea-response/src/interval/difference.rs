use super::Effects;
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
    // A subnormal difference lies on the common lattice and is exact.
    predecessor(d)
}

/// Round a normal d down by one representable step toward minus infinity.
///
/// Write |d| = m 2^e, 1 <= m <= 2 - eps. In spacings of eps 2^e the
/// exact decrement is m(1 + eps)/2, strictly between 1/2 and 3/2.
/// At a positive power of two the gap below can halve, making the
/// decrement 1 + eps of those smaller gaps, still nearest to one.
/// The smallest normal has the ordinary gap on both sides. One fused
/// rounding is essential there because the decrement can be subnormal.
#[inline]
fn predecessor<T: RealField>(d: T) -> T {
    let step = (T::ONE + T::EPSILON) * (T::EPSILON / (T::ONE + T::ONE));
    (-d.abs()).scalar_fmadd(step, d)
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

#[cfg(test)]
mod lattice {
    use super::predecessor;
    use crate::trace;
    use eunomia::RealField;
    use proptest::prelude::*;
    use tracing::info_span;

    fn check<T: RealField>(x: T, next: impl Fn(T) -> T) {
        let values = info_span!("arrange").in_scope(|| [x, -x]);
        let result = info_span!("act").in_scope(|| values.map(predecessor));
        info_span!("assert").in_scope(|| assert_eq!(result, values.map(next)));
    }

    #[test]
    fn both_sides_of_every_normal_binade_through_unity() {
        trace::traced(|| {
            for e in 1..=127 {
                let x = f32::from_bits(e << 23);
                for y in [x, x.next_up(), x.next_down().max(f32::MIN_POSITIVE)] {
                    check(y, f32::next_down);
                }
            }
            for e in 1..=1023 {
                let x = f64::from_bits(e << 52);
                for y in [x, x.next_up(), x.next_down().max(f64::MIN_POSITIVE)] {
                    check(y, f64::next_down);
                }
            }
        });
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 1024, rng_seed: proptest::test_runner::RngSeed::Fixed(0xc0ffee), failure_persistence: None, ..ProptestConfig::default() })]
        #[test]
        fn native_neighbors(a in f32::MIN_POSITIVE.to_bits()..=1f32.to_bits(), b in f64::MIN_POSITIVE.to_bits()..=1f64.to_bits()) {
            trace::traced(|| {
                check(f32::from_bits(a), f32::next_down);
                check(f64::from_bits(b), f64::next_down);
            });
        }
    }
}
