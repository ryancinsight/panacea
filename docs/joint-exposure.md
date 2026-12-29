# Matched exposure intervals under Bliss independence

The caller supplies one fixed direct model per distinct agent, all borrowing
the same functional assay record. One exposure record per column supplies
the marginal bounds. Agent identity and column order must agree. A reported
label is local to the assay source. Registry identifiers can link separate
sources. The caller resolves chemical aliases and establishes that the
same specimen, protocol and control apply. The joint domain has its own
source and evidence status.

## Feasible concentrations

Choose the full Cartesian product explicitly or supply a nonempty union
of closed boxes. Each box lists [lower, upper] in marginal column order,
within the corresponding measured or assumed limits. A singleton box is
a particular paired exposure. A union can encode mutually exclusive
regimes. There is no interpolation between boxes. Never mix coordinates
from different regimes. A sloping constraint requires an explicitly
specified covering or enumerated scenarios and is exact only if the
declared set is exact. Coverage levels belong to individual source
records. The output carries no inferred joint confidence level.

## Propagation

At fixed parameters each direct effect increases with concentration.
For independent lethal effects the combination is one minus the product
of survivals, with each partial derivative equal to a product of the
other survivals in [0,1]. Therefore each box has extrema at its two
opposite ordered corners. Only these corners need evaluation. The union
has the smallest box minimum and largest box maximum. The enclosure may
include unreachable intermediate responses. Independence of effects
conditional on concentrations does not imply freely combinable exposures.

The workspace adapter reuses the direct endpoint evaluation and its
[numerical allowance](bounded-exposure.md). It calls the registry Asclepius
IndependentInsults law to fold pairs in column order. The adapter stores
borrowed evidence and models, native corner extrema, outward bounds and
the indices of the regions giving the bounds. Equal bounds keep the
first region. Domain and matching checks precede prediction. An unresolved
feasible endpoint fails the whole operation with its region and agent.
Excluded endpoints never enter the provider.

## Numerical enclosure

Use the same IEEE and elementary-function assumptions as for the direct
interval. Write ε for machine epsilon and η for the least subnormal.
Given two represented probabilities, let h be the larger and l the
smaller. The [Asclepius 0.10.0 `IndependentInsults` implementation](https://github.com/ryancinsight/asclepius/blob/f5261e1d3faf90933d185bf259dccaab8a38ac37/crates/asclepius/src/response/composition/independent.rs)
computes p by fusing the rounded complement of h times l with h.
Its first step from zero is exact, so composing pairs reproduces its
ordered N-agent fold. The complement contributes at most ε l / 2.
The FMA contributes at most ε p / 2 + η / 2 by the half-spacing bound
at the rounded result. Since p ≥ h ≥ l, the total is at most ε p + η / 2.

At each step expand the lower and upper predictions outward by
2ε p + 2η, computed with one FMA. Rounding the radius costs at most
ε(2ε p + 2η)/2 + η/2. The final addition or subtraction costs at most
ε(p + rounded radius)/2 + η/2. For either precision the remaining
allowance exceeds ε p + η/2. Zero inputs preserve their partner exactly
and a unit input gives one exactly. A result rounded to one alone does
not establish saturation. Intersect with the bounds implied by dominance
of both inputs and the unit ceiling. Monotonicity gives containment by
induction, then taking the hull preserves containment over all regions.

For R boxes and N agents, validation costs O(N² + RN) including duplicate
identity checks. Prediction costs O(RN) with constant extra storage.
The Cartesian case uses one box. Neither step enumerates a corner product
or allocates a collection of predictions.

## Independent reference

Run the [two-agent example and generated cases](../crates/panacea-response/tests/joint.rs)
through the public API.

```sh
cargo test --locked -p panacea-core --features pharmacodynamics --test joint_exposure
cargo test --locked -p panacea-response --test joint
```

For unit midpoints, slopes and maxima, [0,4]² gives [0,24/25].
Restricting the domain to [0,1] × [3,4] and [2,3] × [0,1] gives
[2/3,9/10]. The minimum comes from the second region and the maximum
from the first. Mixing marginal extrema across regions fails this case.

For three agents use squared integer doses a², b², c² scaled by a common
power of two, with midpoints 1, 4, 9 scaled the same way, slopes 1/2, 1,
3/2 and ceilings 1, 3/4, 1/2. The three killed counts are a, 3b², c³
out of a+1, 4(b²+4), 2(c³+27). Enumerate the seven disjoint outcomes
with at least one kill. All counts and products fit within 72,800 for
indices 0 through 4. For every feasible grid point, test the signs of
the fused residuals bound × total − killed, with no containment tolerance.
All integers are exact in both precisions and no nonzero residual on
this grid can round to zero. The seed 0xEC500008 generates 256 pairs of
boxes with scale exponents from −149 to 123 in binary32 and binary64.

A separate tightness check allows 112ε. Each of three direct intervals
contributes at most 32ε on this grid. Each composition adds at most 8ε
including the 2ε expansion, rounding and reference division. Each
partial derivative is at most one, so errors add. Halfway cases at
one half check both tie directions. Controls, tiny effects, permuted
agents, different assays, excluded unresolved endpoints and invalid
late regions exercise the failure and provenance contracts.
