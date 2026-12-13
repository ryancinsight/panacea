# Matched exposure uncertainty over time

## Domain

Uncertainty is a nonempty finite set of named scenarios. Each scenario
specifies the entire [tracer course](response-course.md), a source and
evidence status for the joint choice of PK models. The schedule contains
Aequitas durations measured from the same input event. The validator compares
the Horae input instant before comparing offsets. All scenarios use the same ordered agents, elapsed
offsets and fixed assay fits. Registry identifiers can link sources.
Reported labels belong to their assay source. IDs are case-sensitive,
unique within the set, nonempty and free of surrounding whitespace.

For scenario s, agent j and offset t, evaluate the one-compartment
concentration C(s,j,t) with that scenario's fixed PK parameters. The
direct response p(s,j,t) uses the jth fit. Conditional on the matched
exposures, the independent response is

    P(s,t) = 1 − ∏ⱼ (1 − p(s,j,t)).

The feasible paths are exactly the rows P(s,·). Mixing columns across
scenarios admits undeclared joint inputs. Sorting responses at each
offset and following one rank can change scenarios at a crossing.

## Two views

Use the trajectory iterator for any calculation involving multiple
offsets. A trajectory borrows one scenario for its lifetime. Each sample
retains the scenario, PK evidence, assay, elapsed offset and agent order.
Use the envelope iterator for pointwise comparisons. It reports the
range of each represented concentration and of the native combined
prediction, with the IDs that attained each extremum. The first declared
scenario wins an exact tie. A separate outward enclosure accounts for
response arithmetic at the represented concentrations. A bound widened
for rounding need not be attainable.

No interpolation, distribution, marginal recombination, probability of
coverage, feedback or cumulative biological loss is inferred. A discrete
set is exact only for the alternatives supplied. It cannot certify an
unsampled continuous parameter range.

## Validation and failure

Reject invalid metadata, duplicate IDs, invalid tracer courses, clock
differences and identity mismatches before returning either view. Reject
a failed envelope at the affected offset with the scenario ID and the
original indexed sample error. Never discard a failing scenario. Other
offsets and trajectories are independently evaluable.

## Propagation and storage

Bind the ordered direct models and scenario slice with
`ResponseScenarios::new(&models, &scenarios)`. Iterate
`set.trajectories()` and then `path.samples()` for labeled predictions.
Iterate `set.envelopes()` for the per-offset summaries. Both iterators
are lazy, double-ended and independently replayable.

The two views share a statically dispatched fold. Each model runs once
per agent, scenario and requested offset in that view. For envelopes,
apply the [direct allowance](bounded-exposure.md) to each prediction
and combine those bounds with the [joint allowance](joint-exposure.md)
within the same scenario. By monotonicity of independent response, the
exact response to the represented inputs lies in that scenario's interval.
Taking the least lower and greatest upper bound encloses their union.
This inherits the documented IEEE and native math assumptions. It does
not enclose rounding in PK or unit conversion. The reported min and max
IDs refer to unpadded native values.

For S scenarios, N agents and K offsets, a full replay costs O(SNK)
time and O(N) working storage with no heap allocation. Validation scans
for duplicate IDs and agents without scratch storage, using O(S² + SN²)
identity comparisons. Sharing one clock slice costs O(K) clock checks.
Distinct clock slices are compared by value and can cost O(SK).

## Independent reference

With unit midpoints, slopes and ceilings, a fast scenario has
concentrations (8 × 2^−t, 1/4) and a steady one has (1, 2).
Each table row is a complete path.

| Scenario | 0 s | 2 s | 5 s | Drop over 5 s |
| --- | ---: | ---: | ---: | ---: |
| fast | 41/45 | 11/15 | 9/25 | 124/225 |
| steady | 5/6 | 5/6 | 5/6 | 0 |

Following the larger prediction at each offset gives a drop of 7/90,
which neither path realizes. Mixing the two initial concentration
maxima gives 26/27, larger than any feasible initial prediction.

The [generated reference](../crates/panacea-response/tests/scenarios.rs)
uses three alternatives, two agents and offsets 0, 1, 3 and 4 seconds.
Initial concentrations are a and b times a shared power of two, which
is also the midpoint. For rates r ln 2 and q ln 2 per second, put
x = 2^(rt) and y = 2^(qt). Of (a+x)(b+y) equally likely pairs, xy
survive. This counts outcomes independently of the provider fold.
With a,b in 0..8 and r,q in 0..2, all counts fit in 69,696 and are
exactly representable in both precisions. The seed 0xEC500010 generates
256 sets per precision, including binary scales from −96 through 96.

Test each rational against both outward bounds by the sign of the fused
residual bound × total − killed, with no containment tolerance. This
also checks the ideal decay on this grid. Positive results are normal
and no nonzero residual can round to zero. Separately check accuracy:
the [course analysis](response-course.md) gives 8ε relative concentration
error here since kt ≤ 8 ln 2. For unit slopes and ceilings this adds at
most 2.1ε absolute response error per agent by log sensitivity ≤ 1/4.
The direct evaluation adds less than 7ε per agent. Each partial derivative
of the joint response is at most one. The pairwise FMA and reference
division add less than 2ε, fitting within 32ε overall.

For the 64ε tightness check, a direct radius is at most (16+8d)εp
plus subnormal terms, where d is the exponent gap to one. For d = 0
or 1 this is at most 24εp. For d ≥ 2 the excess above 24εp is bounded
by 8(d−1)2^(1−d)ε ≤ 4ε. With native effects p and q the two linear
contributions are therefore bounded by
24ε[p(1−q)+q(1−p)] + 8ε ≤ 32ε.
The quadratic term, rounding the radii and endpoints, and the pairwise
allowance contribute less than 8ε on this normal grid. Together with
the preceding accuracy budget of less than 21ε this fits inside 64ε.

```sh
cargo test --locked -p panacea-core --features pharmacodynamics --test matched_scenarios
cargo test --locked -p panacea-response --test scenarios
```
