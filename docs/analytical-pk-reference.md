# Analytical PK reference

This example follows an abstract tracer in a single well-mixed compartment of constant volume after an instantaneous input, with only first-order elimination. It has no active drug, disease calibration, dosing recommendations, or efficacy claims.

With initial amount A₀, volume V and nonnegative elimination rate k, separation of dA/dt = −kA gives A(t) = A₀ exp(−kt). The concentration is A(t)/V, and the eliminated amount is A₀ − A(t). Both amounts are nonnegative and their sum is A₀ up to rounding. The implementation uses Aequitas SI quantities and Eunomia scalar operations. `k` is a `FirstOrderRateConstant`. The example builds a one-second half-life with `from_half_life`. Tests cover both native precisions, conservation, tiny time, zero elimination, invalid input and examples of underflow in intermediate calculations. Extreme finite and subnormal values still have floating-point rounding limits.

Run `cargo run -p panacea-core --example one_compartment`. The dimensionally typed example reports 2.000, 1.000 and 0.500 mol/m³ at zero, one and two seconds. Exposure integrals, multiple compartments, reference dataset calibration, and independent qualification are follow-up milestones, not claims of this change.

## Rate-time underflow

Let `x = k·t`, let `p` be the native significand width, and let `δ` be the
least positive subnormal. If the rounded positive rate-time product is below
the normal floor, including when it rounded to zero, then the exact `x` is
below twice the smallest normal. For the supported binary32 and binary64
formats, `x/2 < 2^(-3p)`.

The inequality `x - x²/2 < 1 - exp(-x) < x` bounds the true eliminated amount
strictly below the exact linear product `a·k·t`. Multiplying the three
significands as integers gives a product smaller than `2^(3p)`. The rounding
midpoints in its destination binade lie on the exact product's dyadic lattice.
For a non-midpoint, the relative gap to a midpoint is at least `2^(-3p)`.
Consequently the exponential correction affects rounding only at an exact
midpoint, where the lower neighbor is the correct result. The same bound leaves
the rounded remaining amount at its original value.

For a concentration in the first binade, division is computed in units of `δ`
using the exact integer numerator and denominator. At a non-midpoint, the
relative gap is at least `1/(2·numerator)`, which exceeds the decay correction.
Exact midpoint quotients round down at positive time. A dyadic quotient of
two p-bit significands has at most p significant bits after cancellation, so
an ordinary normal or overflow midpoint with p+1 bits cannot equal that
quotient. The nonzero gap on those lattices likewise exceeds the correction.
Zero time preserves ordinary ties-to-even division and the sign of the zero
eliminated amount.

The exact product uses three 64-bit words on the cold path. Eunomia supplies
native scaling and exponent extraction. The floating-point encoding of an
integral significand is exact during conversion to or from the integer
representation. The exact limb multiplication and final rounding run without
a wider floating-point computation or heap allocation. This midpoint proof
applies to the underflow regime.

## Normal decay

For a positive rounded rate-time product `x`, evaluate the smaller of
`exp(-x)` and `-expm1(-x)` directly. They cross at `ln(2)`. The other
fraction is at least one half, up to rounding at the crossover, so subtracting
the smaller fraction from one avoids cancellation.

Let the exact rate-time product be `x + e`, and let `u` be unit roundoff.
For a normal `x`, the absolute rounding error satisfies `abs(e) <= u*x`.
When `x < ln(2)`, convexity gives
`exp(u*x) - 1 <= u*(exp(x) - 1)`. This bounds the relative perturbation
of both fractions by `u` on this interval.

Above the crossover, the fused subtraction `fma(k,t,-x)` recovers the
discarded product residual, subject to rounding if that residual falls
below the native lattice. Correct the directly evaluated decay by
`decay - e*decay`. The relative Taylor remainder to the original decay is
at most `exp(abs(e))*e²/2`. In the normal-decay range, `abs(e)` is at most
`2^-18` for binary32 and `2^-44` for binary64, making the remainder
smaller than unit roundoff in each format. Rounding the correction
multiplication applies to its small magnitude before the rounded subtraction.
The scaled path receives the same residual when it needs to round remaining
amount or concentration near the subnormal boundary.

## Late decay

When the decay factor or remaining amount approaches the subnormal range,
the model separates the decay into a bounded exponential and an integer
power of two. A fused multiply-add recovers the rounding error in the
rate-time product. Splitting ln(2) into high and low parts keeps the reduced
exponent accurate. The solver scales the amount and volume before division
and applies the final power of two separately to each output. This preserves
concentration when the remaining amount rounds to zero and allows a finite
late concentration even when the initial concentration would overflow.

## Independent fixtures

The test corpus is generated by
`python3 crates/panacea-core/tests/fixtures/generate_pk_reference.py`. Python
Decimal evaluates the closed-form expressions at 1,800 digits. Integer ratios
are rounded directly to the binary32 and binary64 lattices. The corpus includes
zero time, overflowing division, saturated decay, exact midpoints, and seeded
underflow cases. The well-scaled cases include adjacent representable
times around the half-life crossover and products whose exact dyadic
value needs more bits than the native scalar carries. The ordinary
comparison uses four machine epsilons to account for the native
transcendental, correction, and final rounding errors. The balance check allows one additional epsilon for the sum. The
late-decay fixtures cover both sides of the exponential's normal and zero
rounding boundaries and compare within four units in the last place. These
budgets apply to the tested cases.
