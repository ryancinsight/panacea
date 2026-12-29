# Bounded exposure at a fixed pharmacodynamic fit

Given a qualified zero-baseline Hill fit and an explicit finite concentration
interval [a,b], DirectCellKill::predict_interval maps both endpoints through
the [Asclepius Hill law](direct-response.md#response-dependencies).
The fit, source, agent, exposure evidence and any reported confidence
level remain available by reference. The adapter returns
the two native predictions and a separate outward enclosure in dimensionless
kill fractions. The result is a conditional prediction. The only varying
quantity is concentration. Parameter uncertainty, temporal dependence,
and statistical calibration are outside this model. For multiple agents
use the [joint exposure domain](joint-exposure.md).

For a positive midpoint k, slope h and maximum m, p/(m−p) = (c/k)^h
increases for c > 0. The inverse odds map also increases and p(0) = 0 by
continuity. Thus p([a,b]) = [p(a),p(b)]. Sampling has no role in the
production calculation. The provider handles numerical evaluation. Use one
call for a singleton and two otherwise, with no allocation. Propagate loss
of resolution with the failing endpoint. Never replace it with zero.

Use the existing Aequitas molar uncertainty variants and validation rules.
Require 0 ≤ a ≤ b < infinity. Bind source-scoped labels to the originating
assay source. A reported interval carries no confidence interpretation.
Keep the input level for a confidence interval without inferring a new
coverage probability. Neither a spread statistic nor an absent interval
supplies finite endpoints. Avoid constructing an artificial point estimate
to validate a range that includes the untreated control.

## Numerical enclosure

Endpoint predictions are the same values as the point API returns. A
rounded singleton generally cannot enclose a real value such as 1/3.
Use the hull of both endpoint enclosures, intersected with [0,m].
This retains both native estimates even when rounding reverses their
order. Zero is exact. At the midpoint compare twice the prediction with
m to select the adjacent subnormal when halving m rounds a tie.

The following forward error budget is conditional on the
[Asclepius 0.10.0 Hill implementation](https://github.com/ryancinsight/asclepius/blob/f5261e1d3faf90933d185bf259dccaab8a38ac37/crates/asclepius/src/response/pharmacology/hill.rs),
IEEE binary32 or binary64 round-to-nearest with gradual underflow and
at most two ulps per native log, log1p and exp. Recheck those assumptions
on a provider or arithmetic change. It covers represented inputs after
unit conversion. Write ε for machine epsilon, η for the least positive
subnormal, p for a positive native prediction and
d = floor(log₂ m) − floor(log₂ p). The radius is

    (16 + 8d) ε p + 8η.

- Let z = h |log(c/k)|. In the provider's close-ratio branch the
  subtraction is exact by Sterbenz's lemma. The relative condition of
  −log(1−x) is at most two for x in (0,1/2]. In the wide branch
  the reciprocal is at least two, so the log attenuates relative errors
  up to a factor 1/ln 2. If the reciprocal overflows, the log difference
  exceeds 88 in binary32 or 709 in binary64 and the sum of the log
  magnitudes is less than twice the difference. Allowing two ulps per
  logarithm and half an epsilon per normal arithmetic operation gives
  |ẑ−z| ≤ 6ε z + η for the represented exponent argument. Overflow
  of that argument saturates the high branch or fails the low branch.
- Write f for the exact response evaluated at ẑ with the original side
  of the midpoint. The remaining exponential has error at most
  2ε exp(−ẑ) + 2η. Both rational branches have relative sensitivity
  at most one to this exponential. The addition, division and possible
  multiplication contribute at most three half-epsilon roundings plus
  subnormal rounding. Together |p−f| ≤ 4ε f + 4η.
- Above the midpoint f ≥ m/2. The derivative magnitude is bounded by
  m exp(−z). Since max z exp(−z) = 1/e, the argument error contributes
  at most 2.3ε m + η. Below the midpoint and for p ≥ 16η, f > p/2
  implies ẑ < (d+2) ln 2. The log of the response has derivative
  magnitude at most one. Thus the relative change from the argument
  error is bounded by exp((6ε ẑ + η)/(1−6ε)) − 1, below
  4.2(d+2)ε for d ≤ 149 or 1074 in the respective formats.
  For p < 16η the low branch has f < 21η. Up to ẑ = 2048 the same
  exponential bound contributes less than 0.04η. Beyond that, both
  low-branch effects are below η.
- Combining the bounds and expressing f in terms of p leaves room
  in the radius for rounding the fused radius and each final sum or
  difference. The high branch uses m ≤ 2f. The low branch needs
  less than (13 + 5d)ε p + 5η before these final roundings. The
  exponent scaling keeps the allowance proportional to tiny effects.
  This is an analytical budget under the stated library assumptions,
  not a proof of correct rounding for the library itself.

## Exact containment reference

Run both suites from the workspace.

```sh
cargo test --locked -p panacea-core --features pharmacodynamics --test exposure_evidence
cargo test --locked -p panacea-response --test bounded
```

For c = a² 2^s, k = b² 2^s, h = j/2, m = r/8, the independent reference
is the rational N/D = r a^j / (8(a^j+b^j)). The integers a and b
are at most 16, j runs from 1 through 5 and r from 1 through 8.
Both N and D are exactly representable in 24 significand bits. Check
the signs of fused L D − N and U D − N at the endpoints and every
interior grid point. No nonzero residual on this grid can underflow.
There is no containment tolerance. A separate tightness check rejects
vacuous ranges. The radius is at most 24ε m + 8η since p/m ≤ 2^(1−d)
for d ≥ 1. Allow 6.3ε m for the provider and two half-epsilon
roundings for the bound and the divided reference within 32ε m on
this normal-output grid.

The fixed seed 0xEC500007 exercises both precisions. Additional cases
cover different molar units, a nonrepresentable singleton, steep adjacent
inputs, ties, source identity, invalid intervals and each unresolved
endpoint. For the reciprocal-overflow cases the odds are 2^-34 and
2^-262 respectively. For either t the response t/(1+t) lies strictly
between the representable values t(1−ε) and t.
