# Paired change in response

## Contract

Change is the signed difference in the fraction killed, destination
minus origin. An increase is positive. These are two independent assay
readouts at fixed fits. There is no cumulative cell loss or rate estimate.

For named PK scenarios use **indices** into the common schedule of
elapsed durations. Allow reversal and repeated indices. Evaluate both
requested endpoints within one scenario before reducing over scenarios.
Skip unrelated offsets. A path failure invalidates the result, with its
original scenario ID, index, time and agent. Validate both indices first.
A repeated index still requires a valid prediction. For identical
represented concentration vectors the change is exactly zero.

For continuous concentration uncertainty the caller may instead supply
one explicitly matched pair of rectangular exposure domains at distinct
elapsed offsets. Every concentration combination in that product must
be admitted. Use the same ordered agents and source-scoped identities
and a single set of fits. Do not use this product to represent a set of
correlated parameter trajectories. The caller establishes the common
input event and applicability of the PK concentrations to the assay.

## Bounds

For each path, if L and U enclose the response then
[L₂ − U₁, U₂ − L₁] encloses its change. Take the hull only after these
paired subtractions. Subtracting pointwise extrema instead can introduce
impossible changes. Keep the native min and max and the first ID
attaining each, separate from outward rounding. Use the same interval
subtraction on the two continuous boxes. Since each response is
coordinatewise nondecreasing, the opposite corners attain the exact
change extrema on a product of boxes. The arithmetic assumptions and
limits of the [joint response](joint-exposure.md) apply at the supplied
or represented concentrations. Bounds do not include PK roundoff.

The native subtraction d = x − y can round inward. For nonnegative
x and y, FastTwoSum with the larger magnitude first gives the exact
residual (x − d) − y if x ≥ y and x − (d + y) otherwise. There is no
overflow for probability operands. Under gradual underflow a subnormal
difference is exact on the native lattice. If the residual is negative,
move d down one spacing. Reverse operands and negate for an upper
bound. This keeps exact differences unchanged.

For normal d write |d| = m 2^e with 1 ≤ m ≤ 2 − ε. The exact decrement
|d| ε(1 + ε)/2 lies strictly between half and three halves of a spacing
ε 2^e. At a positive power of two with a smaller gap below, it is
1 + ε times that smaller gap. One fused multiply-add therefore rounds
to the immediate predecessor, even at the normal/subnormal boundary.
Compute the factor first and preserve the single final rounding.

## Simultaneous coverage

For a full product of marginal confidence intervals with levels cᵢ
on the same experiment, the union bound on at least one miss gives
max(0, 1 − Σᵢ(1 − cᵢ)) as a lower bound on simultaneous coverage.
This requires calibrated marginals and fixed response parameters.
It assumes no probabilistic independence. The same bound applies to
the image of the product because joint containment implies containment
of the response change. It is conditional on the stated input levels,
not evidence of calibration. A reported range without a level leaves
coverage absent. A zero guarantee is distinct from missing information.
No confidence level can be deduced from the finite scenario list.

Fold the levels using max(0, a+b−1). When both values are below 1/2
the result is zero. Otherwise 1−max(a,b) is exact by Sterbenz's lemma.
Subtract this complement from the smaller value with downward rounding
and clamp at zero. Monotonicity preserves the guarantee at every step.
Continue checking for missing levels even after a zero bound.

## Verification and cost

Use `set.paired_change(from, to)` for the hull or the same method on
one trajectory for its witnesses. Only the requested offsets are read
after validation. With S scenarios and N agents, this costs O(SN)
and O(N) stack space without a trajectory matrix. For an explicitly
rectangular pair use `IntervalChange::predict(&models, &pair)`.
The shared corner fold uses constant auxiliary space. The duplicate
identity check takes O(N²) comparisons without a heap index.

The [independent reference](../crates/panacea-response/tests/paired_change.rs)
uses seed 0xEC500011 and 256 sets per precision. For two agents, the
[integer survival counts](matched-scenarios.md) with initial multiples
0 through 4 and rates 0 or ln 2 give denominators at most 20².
Subtract the fractions by integer cross multiplication. Both numerator
and denominator have magnitude at most 160000, exactly representable
in binary32 and binary64. Check each bound by the sign of its fused
residual with no tolerance. On this normal grid a nonzero residual
cannot underflow. Two native errors below 21ε each, subtraction and
one reference division fit in 64ε. Two outward budgets below 61ε each
plus directed subtraction and reference division fit in 128ε. These
accuracy checks are separate from containment.

For the crossing fixture the changes are −124/225 and zero. For the
continuous two-agent fixture the endpoint ranges are [1/2,7/8] and
[1/2,5/6], hence the change spans [−3/8,1/3]. Four marginal levels
of 15/16 give a conditional joint lower bound of 3/4.

```sh
cargo test --locked -p panacea-core --features pharmacodynamics --test paired_exposure
cargo test --locked -p panacea-response --lib --test paired_change --test scenarios --test panel
```
