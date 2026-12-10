# 0.6.0 PBPK source qualification

The cases exercise the supported models through Horae using the Aequitas
quantities and Eunomia native scalars that Panacea exposes to callers.
Each case uses an abstract, uncalibrated tracer. All fixture parameters are
assumed exact for the numerical test, with no associated species, assay,
sampling uncertainty, or measured data. Clinical calibration is a separate roadmap item. The
[MoBi comparison](mobi-reference.md) qualifies the first-order compartment interface.

The [input table](../crates/panacea-core/tests/fixtures/pbpk/cases.tsv)
gives rates and affinities in SI. Frequencies are in s⁻¹, volumes in m³,
permeability PS in m³/s, capacity Q in mol/s, and Kₘ, competitor I and Kᵢ
in mol/m³. The free fractions and molar formation yield are dimensionless.
Initial tracer amounts are in mol. All cumulative ledgers start at zero.

- **Coupled passive** exercises absorption, elimination, both parent
  compartments, independent metabolite elimination and all three unbound
  exposures. The barrier has passive transfer and zero active capacity.
- **Unopposed efflux** and **competitive efflux** isolate the nonlinear
  barrier with passive and saturable transfer both active. They start at the
  same plasma and brain amounts. Only the fixed competitor changes.
  Active efflux exceeds passive influx at time zero in the first case.
  Competition reduces efflux enough to reverse net transfer in the second.

The [comparison table](../crates/panacea-core/tests/fixtures/pbpk/trajectories.tsv)
records four checkpoints, at 0.25, 0.5, 1 and 2 s. D, P, R and B denote
the parent depot, total plasma, cumulative removal and total brain amounts.
M and W are circulating and eliminated metabolite. Uₚ, Uᵦ and Uₘ are
unbound exposures in mol·s/m³. The test also checks the three instantaneous
unbound concentrations and the molar tracer ledger.

## Independent references

The Python generator keeps total concentrations in plasma, brain and
metabolite and accumulates unconverted parent loss directly. It projects the
concentrations to amounts with the declared volumes and reconstructs R from
unconverted loss divided by one minus the fixed yield. Rust keeps amount
coordinates and derives unconverted loss from R.

For the linear coupled case, the generator uses the exponential action
Σ(tA)ⁿx/n! through degree 112. Its concentration-state operator has maximum
absolute row sum at most 3/s, hence t‖A‖∞ ≤ 6. The remaining terms have
successive magnitudes bounded by 6/114 times their predecessor after the
first omitted term. This bounds the tail by
‖x‖∞·6¹¹³/(113!·(1 − 6/114)) in the reference coordinates.
The exposure and loss terms are included in the same exponential action.

For the isolated barrier let S = P + B, gₚ = fₚ/Vₚ and gᵦ = fᵦ/Vᵦ.
The scalar equation for brain amount b is

    b' = a − c b − Q b/(K+b),   a = PS gₚ S,
    c = PS (gₚ + gᵦ),          K = Kₘ (1+I/Kᵢ)/gᵦ.

Writing r and s for the positive and negative roots of
aK + (a − cK − Q)b − c b² gives

    1/b' = A/(r−b) + B/(b−s),
    A = (K+r)/(c(r−s)),   B = (K+s)/(c(r−s)).

Integrating yields two logarithms with coefficients A and B. Elapsed time
increases monotonically along the interval from the initial amount toward r.
Bisection in that interval gives b at each checkpoint with at most
2⁻²²⁰ of the initial interval as the final bracket width. Integrating
b/b' gives the two logarithms with coefficients rA and sB, plus
−(b−b₀)/c. This gives brain AUC after multiplying by gᵦ. Plasma AUC follows
from the complementary integral of S−b.

The [generator](../crates/panacea-core/tests/pbpk_reference.py) repeats the
calculation at 70 and 90 decimal digits and requires the exported 17-digit
values to agree. It also implements classical RK4 independently in
concentration coordinates. Its discrete rows give a separate reference for
the numerical error at 8, 16 and 32 steps per second. Regenerate or verify
with Python 3.11 or later.

    python3 crates/panacea-core/tests/pbpk_reference.py --check
    cargo test --locked -p panacea-core --features compartment-pk --test pbpk_qualification

## Acceptance and measured refinement

Check all nine discrete coordinates in binary32 and binary64. At each
checkpoint, the continuous error allowance is the independently computed
discrete error plus the execution roundoff allowance. For n steps the
roundoff allowance is (1024n + 16) machine epsilons in fixture SI units.
This conservative bound applies only to the recorded grids and scales.

In these fixtures stage amounts and AUCs have magnitudes below eight.
The concentration projections use dyadic scaling. Each scalar rate path
uses fewer than a dozen rounded operations on bounded significands and
quantities. Bounding the rate evaluation locally by 48 epsilons per
coordinate, the most sensitive scaled Jacobian has row norm at most one.
In order through RK4, the perturbed stages receive at most three fused
updates, with weights h/2 and h on the nonzero links. The final combination
has four fused updates and weights summing to h ≤ 1/8. Substituting these
bounds through the four stages gives a local allowance of 96 epsilons
per coordinate, including conversion of the weights.

For the linear case the discrete amount map is positive. Shifting its
amount operator by qI with q ≥ the largest loss rate leaves a nonnegative
matrix, and the coefficients of R(hA) after shifting are nonnegative on
these grids. The conserved ledger
D + P + B + M + W + (1−yield)R bounds each propagated amount perturbation.
The AUCs add at most the largest free scale 1/2 m⁻³ integrated over the
two-second interval. For the nonlinear cases 0 ≤ −h·∂b'/∂b ≤ 1 on the
nonnegative domain. The scalar RK4 map is nonexpanding in b at fixed S.
Its sensitivity per step to S is at most h PS gₚ = h/2, from the same
nonnegative stage sensitivity recurrence. Thus an absolute perturbation in
each reported input propagates by a factor below nine over the interval,
including the two AUC coordinates. The amount ledger itself accumulates
only the local rounding errors in its six weighted terms. The 1024n part
covers both estimates and the final 16 epsilons covers projection and
reference rounding.

For binary64, require the maximum observed error against the continuous
reference to decrease by at least eight on each grid halving. Fourth-order
asymptotics predict sixteen. The extra margin allows higher-order terms on
these finite grids. Binary32 uses the discrete comparison and the absolute
continuous error allowance, since native rounding can dominate the finest
grid. The table gives the independent discrete-to-continuous maxima across
all coordinates and times.

| Case | 8 steps/s | 16 steps/s | 32 steps/s |
| --- | ---: | ---: | ---: |
| Coupled passive | 1.42787 × 10⁻⁵ | 8.10227 × 10⁻⁷ | 4.82555 × 10⁻⁸ |
| Unopposed efflux | 6.96959 × 10⁻⁵ | 3.64029 × 10⁻⁶ | 2.08137 × 10⁻⁷ |
| Competitive efflux | 4.05358 × 10⁻⁶ | 2.23045 × 10⁻⁷ | 1.30821 × 10⁻⁸ |
