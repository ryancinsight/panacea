# Gap audit · Panacea development

## 0.7.0-alpha.13 Moirai streaming

Both [drivers](docs/window-decline.md#moirai-integration) preserve scenario,
indices, offsets, native decline and both bounds. All 3,072 seeded window
comparisons against the independent count oracle pass. The cooperative
query yields and wakes once per complete sample budget across paths.
Tests include failure within a partial budget, exact final yields,
invalid windows, first errors, repeated control signs and subnormals.

The initial direct migration cost 0.3–2.9% more per sample. Deriving the
lattice increment from format constants removes repeated exponent and
scaling calls. A zero secondary peak replaces the optional scalar using
the nonnegative maximum identity.

### Paired timing

Apple M4 Max, Rust 1.97 release. A standalone consumer links
[alpha.12](https://github.com/ryancinsight/panacea/commit/4f59141f380690375c2b7b64efadc6da55d0e667)
and the migration in one binary. Use the [benchmark](crates/panacea-response/benches/decline.rs)
fixture and an always-ready source with a 64-sample budget. After warmup,
alternate baseline, direct, cooperative and the reverse order for 20
batches of floor(125000 / (3W)) + 1 queries per variant. Black-box the
validated set and output. Compare witness IDs, indices, time bits and
all three result bit patterns. They match in every batch. A counting
allocator records zero allocations during the timed queries, excluding
input construction. No executor scheduling is timed.

Medians are ns per scenario sample. The last two columns are medians
of within-batch time changes against alpha.12. Negative means faster.
Small changes can reflect measurement noise.

| Precision | W | Baseline | Direct | Cooperative | Direct change | Cooperative change |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| binary32 | 8 | 87.54 | 83.63 | 87.70 | -4.53% | -0.11% |
| binary32 | 32 | 86.36 | 81.95 | 86.06 | -4.97% | -0.12% |
| binary32 | 128 | 86.18 | 81.76 | 85.94 | -5.13% | -0.36% |
| binary32 | 4097 | 85.53 | 80.99 | 83.75 | -5.25% | -2.05% |
| binary64 | 8 | 105.65 | 103.36 | 104.82 | -2.00% | -0.92% |
| binary64 | 32 | 104.50 | 101.33 | 102.78 | -2.63% | -1.19% |
| binary64 | 128 | 104.40 | 101.47 | 103.07 | -2.85% | -1.28% |
| binary64 | 4097 | 103.44 | 100.67 | 100.11 | -2.73% | -2.70% |

These measurements cover two agents with unit Hill fits and three
declared paths. They do not establish latency under executor contention.
Next [minor], qualify consecutive threshold runs on the same path model.

## 0.7.0-alpha.12 maximum decline

The [streaming scan](docs/window-decline.md) matches exhaustive pairs
on all six windows of 256 generated sets per precision. Testing kills
six isolated mutations covering endpoint-only scans, repeated inputs,
tie replacement at the origin or destination, a lower-bound minimum,
and taking both bounds from the native winner. The first run missed
origin replacement. A saturated plateau followed by decay now exposes it.

A local Rust 1.97 release measurement on Apple silicon compared the
public scan with exhaustive reverse paired changes, including the same
native and outward maxima. Three scenarios used two agents, unit fits,
initial concentrations (2,1), (3,4), (5,0.25), rates 0.125 per second
and equally spaced offsets from 0 to 1 second in binary64. Six batches
alternated order, timing 10000/W scans and eight exhaustive queries
per batch with inputs and outputs passed through black_box. Medians in
microseconds per query are local observations, without a timing gate.

| Samples W | Scan | Exhaustive |
| --- | ---: | ---: |
| 8 | 2.68 | 17.66 |
| 32 | 10.36 | 312.35 |
| 128 | 40.65 | 4987.10 |

Results cover scheduled readouts at represented concentrations. No
between-sample or parameter uncertainty guarantee follows. Next [minor],
qualify consecutive threshold runs against exhaustive subwindows.

## 0.7.0-alpha.11 paired response change

[Within-path subtraction](docs/paired-change.md) retains scenario identity
and fails on either unresolved endpoint. The independent count oracle
covers 256 sets per precision. Reusing the origin at both endpoints
or taking the destination from the first path for every row each breaks
the generated reference, crossing and late-failure tests. Continuous
boxes require an explicit product domain and calibrated levels for the
coverage guarantee. No PK parameter or fit uncertainty is inferred.

[Provider parity](https://github.com/ryancinsight/panacea/issues/54)
now has a fused observed-panel entry point. The registry method remains
on Asclepius 0.5.0. The [0.6 release plan](https://github.com/ryancinsight/asclepius/actions/runs/48943575136)
still selects the 0.5.0 cohort and the adapter requires unindexed Coeus
0.16 crates. Keep the Git provider isolated until registry qualification.

[Unit typing](https://github.com/ryancinsight/panacea/issues/55) now
uses one scale-checked bridge with Eunomia 0.12.2 across both versions.
The public schedule still accepts durations. Callers establish the
shared origin. Aequitas supplies the catalytic activity concentration
dimension but the turnover estimate still uses Frequency until a
semantic rate type and migration are available.

## 0.7.0-alpha.10 matched exposure scenarios

[Crossing trajectories](docs/matched-scenarios.md) distinguish attainable
paths from a sequence of pointwise maxima. Exact outcome counts check
256 seeded sets in each precision. Binding every ID to the first course
fails all four adapter tests. Silently skipping a failed row or replacing
the first witness on a tie each fails the late-failure test.

Only declared joint alternatives contribute. The course uses the fused response adapter for
small effects. [Core provider parity](https://github.com/ryancinsight/panacea/issues/54)
and [clock and unit typing](https://github.com/ryancinsight/panacea/issues/55)
remain open. Offsets must refer to a common origin established by the caller.

## 0.7.0-alpha.9 time-indexed response

The [fixed-fit course](docs/response-course.md) replays 21 MoBi times
and 256 seeded schedules per precision. A third tracer checks agreement
with the joint interval API. Replacing elapsed time with the sample index
fails four tests. Treating an underflowed concentration as a control fails
one. Dropping subsequent agents from the combination fails three.

The course uses simultaneous inputs and point PK parameters. It predicts
separate assay responses without carrying biological state between times.
The scenario iterator above retains whole-course identity.

## 0.7.0-alpha.8 matched exposure intervals

[Joint propagation](docs/joint-exposure.md) checks 256 seeded pairs of
feasible regions per precision against disjoint outcome counts. Replacing
the region list with the full marginal product fails three tests. Removing
the composition allowance fails the tiny-effect and halfway tests.
The adapter streams regions and preserves the shared assay and exposure
records. Unresolved feasible endpoints fail the entire prediction.

The domain is a finite union of closed boxes. Curved constraints require
an explicit covering or discrete scenarios. No joint probability or
temporal dependence follows from marginal confidence levels.

## 0.7.0-alpha.7 bounded exposure uncertainty

[Endpoint verification](docs/bounded-exposure.md) checks 256 seeded intervals
in each precision against an independent integer oracle. Removing the
outward radius fails four adapter tests. The property shrinks to [0,1]
with midpoint 81, slope 1/2 and maximum 1/8. The unguarded upper endpoint
misses the exact 1/80 response. The result retains two borrows and four
scalar quantities. Both endpoints use the same pinned Asclepius point API.

The numerical allowance depends on the documented native math accuracy.
No new registry dependency enters panacea-core. Direct evaluation remains
in the workspace adapter. The joint adapter above supplies
the feasible concentration values for combination propagation.

## 0.7.0-alpha.6 direct response

The [direct reference](docs/direct-response.md) verifies two single-agent
curves and their combination at nine concentrations in both precisions.
Forcing the slope to one fails at 0.0625 µmol/L for the first agent.
The core rejects censored EC50, binding assays, invalid shape parameters
and malformed uncertainty. The adapter keeps one borrowed fit and three
provider scalars. It reports an unresolved positive effect when the
response at a positive concentration falls below native resolution.

[Asclepius #150](https://github.com/ryancinsight/asclepius/pull/150)
landed at 4418c1318b1f1d0c826c0404a140b9e02defe408. Its pending 0.6.0
release remains separate from this source qualification. The published
0.5.0 dependency of panacea-core remains unchanged. The workspace adapter
isolates both Aequitas package identities at the SI boundary. The following
increment qualifies bounded exposure at fixed parameters.

## 0.7.0-alpha.5 pharmacodynamic response coupling

The [response reference](docs/bliss-response.md) couples matched
single-agent cell-kill observations to Asclepius 0.5.0 through its
BiologicalResponse contract. The optional feature retains a
registry-resolvable provider graph and borrows the original evidence.
Verification reproduces published 75% and 99% examples, independently
generated two-agent predictions and exact three-agent event counts in
binary32 and binary64. The three-agent regression rejects dropping an
agent before calling the provider. The adapter reports complete loss
of a positive effect to native rounding. The published provider supplies the cell-kill
independence law. The subsequent increment adds a separate direct response law.

## 0.7.0-alpha.4 enzyme initial-rate kinetics

The [initial-rate reference](docs/enzyme-initial-rate.md) defines the
single-substrate rate law and enzyme normalization basis. The borrowed
model uses the shared saturation kernel and scales by enzyme concentration
before materializing the result. The DPP4 replay checks four concentration
rates computed from the published fit, linear enzyme scaling, and the
reported catalytic efficiency to its printed precision. Native range tests
cover overflow cancellation, underflow recovery, subnormal rounding ties
and explicit final overflow in binary32 and binary64. The underflow
regression rejects premature materialization of the per-enzyme rate.
The all-feature API comparison against 0.7.0-alpha.3 passes 196 applicable
SemVer checks. The next increment qualifies coupling to a supported
response law through Asclepius.

## 0.7.0-alpha.3 saturable transporter uptake

The [uptake reference](docs/saturable-uptake.md) specifies zero-trans initial
rates, the specimen basis and the published GLUT1 parameter replay. The
shared kernel evaluates product, sum and quotient in the native precision.
Brain efflux retains its operation order and couples the same scaled flux
to opposing amount derivatives. Both native precisions exercise the
published-fit predictions, independent integer ratios, maximum finite
values, subnormal results, rounding ties and invalid assay evidence.
The boundary regression rejects an unscaled calculation that returns NaN
at finite inputs. The all-feature API comparison against 0.7.0-alpha.2
passes 196 applicable SemVer checks. The parameter replay uses reported
means and analytically derived rates. The next increment qualifies enzyme
initial rates with an independent published turnover reference.

## 0.7.0-alpha.2 competitive enzyme inhibition

The [competitive inhibition reference](docs/competitive-inhibition.md)
defines the initial-rate ratio, input pairing and scalar range argument.
The borrowed model retains both evidence records. It uses the shared
normalized arithmetic from brain exposure to evaluate complementary
rate fractions without losing a representable small tail. The DPP4
replay pairs published K_i and K_m values and verifies the response to
two substrate concentrations. Binary32 and binary64 cases exercise
the endpoint errors, positive-domain limits and independent integer
ratios. The boundary regression rejects an unscaled calculation that
overflows at finite inputs. All existing PK qualification tests pass
after the arithmetic move. The all-feature comparison against
0.7.0-alpha.1 passes 196 applicable SemVer checks. The next increment
qualifies transporter kinetics.

## 0.7.0-alpha.1 single-site equilibrium target engagement

The [equilibrium-binding reference](docs/equilibrium-binding.md) states
the one-site mass-action contract, the numerical range proof and the
source of the 46 nM measured dissociation constant. The borrowed model
preserves endpoint, assay, provenance, identity and uncertainty. Native
precision tests exercise invalid and censored evidence, measured-input
calculation, extreme values and complementary rounding. The boundary
test rejects the unscaled denominator at the maximum finite inputs.
The all-feature API comparison against 0.6.2 passes 196 applicable
SemVer checks. The next
increment qualifies inhibition with evidence specific to its kinetic
endpoint. Functional response depends on Asclepius's response contract.

## 0.6.2 reference interoperability

The [MoBi reference](docs/mobi-reference.md) records the upstream model,
engine, archive checksum and capture procedure. The two CVODES tolerance
settings produce byte-identical exports. The comparison covers 21
checkpoints in each of two compartments, with independent amounts,
product histories and concentration outputs. Exact first-order
conservation supplies the ledger check. The captured residual is below
one binary32 spacing against the closed form for all 126 output values.
The replay rejects a temporary unit mutation that interprets the rate
as inverse seconds. The all-feature API comparison against 0.6.1 passes
223 applicable SemVer checks. The two cases qualify the supported
first-order conversion mapping.
Packaging detected yanked Serde 1.0.229 artifacts. The ChEMBL feature
now resolves Serde, serde_core and serde_derive 1.0.230.

## 0.6.1 exposure and balance

The [exact discrete reference](docs/metabolite-accounting-reference.md#exposure-and-balance-limits)
qualifies stationary exposure with persisted histories, fully bound pools
with both barrier routes enabled, parent yield endpoints, and retention
without metabolite clearance. The tests exercise public Panacea and Horae
APIs in both native precisions and assert each amount and exposure coordinate.
Both tests reject a temporary mutation that drops metabolite exposure.
The all-feature comparison with the published 0.6.0 API passes all 223
applicable SemVer checks. Synthetic limits establish the stated fixed-parameter contracts. The next
qualification step is externally sourced PK-Sim or MoBi interoperability.

## 0.6.0 registry verification

The [v0.6.0 tag](https://github.com/ryancinsight/panacea/tree/v0.6.0) resolves
to `b984cd025980adc65ed075ff0a4c1b58967a3155` and passed
[tag CI](https://github.com/ryancinsight/panacea/actions/runs/48174563596).
The [crates.io archive](https://crates.io/crates/panacea-core/0.6.0) matches
the uploaded archive and the consumer's downloaded bytes. The registry
SHA-256 is
`e51335cc7664bb14011379c2d9629e07fe35fc1f6e0a0ed46418a35737f498fa`.
A fresh Rust 1.95 consumer with an empty Cargo cache resolves the registry
crate and its Aequitas, Eunomia, and Horae providers. It runs the packaged
one-compartment example and verifies a compartment derivative of
−2 mol/(m³·s). The archived generator reproduces the fixture, and the
archived comparison test passes for both barrier directions and the coupled
metabolite case in binary32 and binary64.

## 0.6.0 source qualification

The release candidate at
[60105580](https://github.com/ryancinsight/panacea/commit/60105580e94f75999a9e6b7671ef0362b46ba612)
passed the hosted source gates. The Rust 1.95 archive has SHA-256
`c5bc21d4bc4502eef7d867d514d1bcca7abbdd8d3968f67e84172edc4916a321`.
The archived generator reproduced the comparison table, and a standalone
consumer replayed both barrier cases with a single registry copy of each
of Aequitas, Eunomia, and Horae. This source receipt records the archived
candidate. The published registry receipt is a separate release gate.

## 0.6.0-beta.1 independent PBPK comparison

The [qualification reference](docs/pbpk-qualification.md) records synthetic
inputs, an independent concentration-state matrix exponential, and the
separated nonlinear barrier equation. The 48 checked rows cover continuous
and discrete results at four checkpoints for three cases. Both native
precisions run the public Horae path, and binary64 resolves fourth-order
refinement across two halvings. Organ-resolved calibration and external
PK-Sim or MoBi replay remain separate roadmap items.

## 0.6.0-alpha.3 primary metabolite accounting

The [metabolite reference](docs/metabolite-accounting-reference.md) defines
a one-to-one molar conversion, explicit metabolite loss, and unbound
metabolite exposure. A projected unconverted parent amount keeps the
parent state prefix and avoids integrating a duplicate loss coordinate.
Evidence covers exact joint Euler steps, a reproducible integer ledger,
independent analytic and discrete RK4 values, yield and representability
boundaries, and rejection without changing the written derivative in
binary32 and binary64. Physiological calibration remains open.

## 0.6.0-alpha.2 brain exposure

The [brain exposure reference](docs/brain-exposure-reference.md) specifies
typed unbound brain concentration and AUC, bidirectional passive transfer, and
a competitive outward flux. The model composes the existing oral ledger and
keeps one fixed-size derivative. Native tests check both transfer directions,
empty-donor signs, exact oral and barrier accounting in a Horae Euler step,
an independent RK4 and analytical reference, and finite fluxes across
intermediate underflow and overflow in binary32 and binary64. Compound-specific qualification remains open.

## 0.6.0-alpha.1 oral exposure

The [oral exposure reference](docs/oral-exposure-reference.md) specifies
single-input first-order absorption, linear elimination and constant
unbound plasma fraction. A four-coordinate Horae state tracks three amounts
and the unbound concentration-time integral. The native tests cover exact
dyadic steps and independent zero-rate, repeated-rate, and distinct-rate
references.

## 0.5.2 registry verification

The [v0.5.2 tag](https://github.com/ryancinsight/panacea/tree/v0.5.2) resolves
to `4b2c755e57514e904654a2319dcb042c0a04a019` and passed
[tag CI](https://github.com/ryancinsight/panacea/actions/runs/47937222082).
The [published archive](https://crates.io/crates/panacea-core/0.5.2) matches
the locally built archive and the registry SHA-256
`141706a007e400970518c5cad301df2cee56a868ee7e9263477d3fbb8c83043e`.
The all-feature API comparison against released 0.5.1 passes 223 checks.
A clean external Cargo 1.95 consumer resolves the registry package and its
providers, runs the packaged compartment example, and asserts a derivative
of −2 mol/(m³·s). The resolved core graph omits Prometheus.

## 0.5.2 integration qualification

The [two-volume reference](docs/compartment-integration-reference.md)
derives a closed concentration trajectory and exact discrete modal
amplitudes. Three RK4 grids qualify fourth-order refinement in both
precisions. Two stiff step sizes verify RK4 amplification, backward Euler
damping, and the residual and state error bounds. A separate case verifies
the rejected negative predictor. The tests run the unchanged Panacea
transport evaluator and Horae stepper. The linear Jacobian adapter belongs
to the non-publishable verification workspace. That workspace's pinned
Prometheus graph resolves Leto 0.52.2 at
`8bf7d38df7f5b9fdc974f2e5203a982a18a5538e` for the Atlas overlay. The next minor milestone
requires documented PBPK reference cases and evidence for exposure balances.
The ChEMBL feature and the locked workspace require `serde_json` 1.0.157,
the first patched release for RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

## 0.5.1 registry verification

The [v0.5.1 tag](https://github.com/ryancinsight/panacea/tree/v0.5.1)
resolves to `1915af41554b5ac0c54c4400eb46c17deb8c1918`, which passed
[hosted CI](https://github.com/ryancinsight/panacea/actions/runs/47836745581).
The [published crate](https://crates.io/crates/panacea-core/0.5.1) archive
matches the registry SHA-256
`ddbb99eac981a56fbac0bc0a49189e9d7d22c77395a329df7b51ab1099fcaa1c`.
A fresh Cargo cache resolved the released providers from crates.io and ran
the archived PK example, obtaining −2 mol/(m³·s) without Prometheus in
the resolved core graph.

## 0.5.1 conservation and positivity

The deterministic property suite uses 256 generated topologies, each
evaluated closed and with independent external clearances in binary32 and
binary64. It compares each species and compartment with integer amount
fluxes, checks the total external loss, and exercises empty concentrations.
Separate cases cover clearance immediately below, at, and above zero,
and the adjacent Horae forward Euler steps around the one-second positivity
limit. The three tests pass on the unchanged 0.5.0 solver. Reversing the
credit to a receiving compartment makes all three tests fail. Omitting
external losses makes the amount-balance property fail. The scope is
transport qualification. The next sprint covers convergence and stiff
integration error against independent trajectories.

## 0.5.0 registry verification

GitHub's `v0.5.0` tag resolves to `4f62718851cded7ca7ed567f3e9394410de6ce1b`,
which passed [hosted CI](https://github.com/ryancinsight/panacea/actions/runs/47393698503).
Cargo published [panacea-core 0.5.0](https://crates.io/crates/panacea-core/0.5.0).
The downloaded archive and the release upload match the registry SHA-256
`1405828c2d30f8bf0eb405810d8783de1182f39aea53d502c16b8f6c2e36a158`.
A consumer outside the workspace with a fresh Cargo cache resolved only
crates.io dependencies and ran the compartment Rustdoc example from the
archive. It asserted a derivative of −2 mol/(m³·s). The resolved core
graph omits the source-pinned Prometheus verification provider.

## Compartment PK verification

The independent tracer starts at four mol/m³ in a two-m³ source. A
first-order conversion rate and a transfer rate of 0.5/s give a source
decay of exp(-t). The four-m³ receiving volume receives its corresponding
share. The exact initial derivative is [-4, 2, 1, 0] mol/(m³·s). The
two-precision Horae trajectory verifies nonnegative accepted states and
volume-weighted conservation against the closed form. Core coverage
includes open clearance, range-normalized transfer, and context for shape
and concentration errors. See [ADR 0008](docs/adr/0008-compartment-balances.md).

Five release runs on an Apple M4 Max with Rust 1.97.0 used
`cargo bench --locked -p panacea-core --features compartment-pk --bench compartment_pk`.
The transport workload has 32 compartments, four species, and 128 edges.
Each run makes nine samples of 25,000 evaluations. The medians of the run
medians were 412.20 ns in binary32 and 415.32 ns in binary64. The observed
ranges were [402.87, 434.84] ns and [409.01, 439.58] ns. The initial
borrowed model used 48 bytes, each edge used 32 bytes, and the optional
destination used 8 bytes in place of the conventional 16 on this target. Each
evaluation uses the caller's state and derivative slices as the provider
buffers.

### Compartment validation and storage

Five counterbalanced pairs on the same machine and workload compare
`535b4882e0a78298ae2477b75f0df39f8c42e500` with the block validator,
derived state length, and indexed receiving rate. Each time is the median
of run medians with the range across all 45 samples.

| Scalar | Baseline ns/evaluation | Candidate ns/evaluation |
| --- | ---: | ---: |
| Binary32 | 422.51 [409.05, 451.24] | 353.58 [339.99, 456.50] |
| Binary64 | 428.83 [410.12, 462.17] | 380.08 [361.81, 1287.34] |

Sample ranges overlap and include candidate outliers. Each model handle
occupies 40 bytes in either precision. Transfer records remain 32 bytes.
The size test reproduces 48 bytes on the baseline before the fix.
Across 992 comparison cases, both precisions return the same diagnostics
and derivative bits, including partial buffers on arithmetic failure.
The committed tests verify first-invalid attribution across block boundaries,
open and internal transport in multiple species, and the derived footprint.

The registry core graph includes Horae 0.4.0, Aequitas 0.5.0, and Eunomia
0.12.1. The separate verification consumer uses Prometheus at
`90cf0e72bf3e0bc490f99e46a110fd1b8b4c4978`. Cargo still reports that
`prometheus-kinetics` is absent from crates.io. The source-pinned consumer
qualifies the coupled behavior, and the core package resolves separately
through published dependencies.

## 0.4.4 ChEMBL import and storage

The target decoder reads the sole component with the parent object and
skips the retained annotations in that pass. A failed typed decode falls
back to the borrowed decoder to preserve outer-record precedence and
component-relative diagnostics. Failed target input can take an additional
decode. Across 436 target cases, import and reload match 0.4.3 in both
native precisions for projected values, archive bytes and diagnostics.

Cached evidence stores one native concentration and its relation. The
borrowed affinity projection supplies the full concentration representation,
including missing uncertainty for point observations. The layout test
reproduces the 256- and 280-byte baseline and verifies a smaller budget.

Three alternating benchmark pairs on an Apple M4 Max with Rust 1.97.0 used
the 0.4.3 source baseline `633053e39a58614de3ed83b727277d366ffee945`,
the optimized candidate, and the same locked release settings and ChEMBL 37
fixture. Times are medians of run medians with the observed 27-sample range.

| Workload | 0.4.3, ns/item [min, max] | Optimized, ns/item [min, max] |
| --- | ---: | ---: |
| Source import | 64160.31 [63225.93, 71808.34] | 43997.43 [43492.33, 45658.34] |
| Snapshot reload | 64409.45 [63521.63, 66010.98] | 44069.61 [43696.80, 44702.64] |
| Cached affinity | 3.52 [3.33, 4.18] | 3.20 [3.05, 3.61] |
| Cached affinity with a 4 KiB blank note | 3.52 [3.34, 3.92] | 3.17 [2.94, 3.53] |
| Snapshot write to a reused buffer | 360.03 [338.53, 377.63] | 354.93 [339.92, 370.23] |

Cached records use 240 bytes instead of 256 in binary32 and 248 instead
of 280 in binary64. The fixture archive remains 35,523 bytes. Projection
and write sample ranges overlap. The paired runs cover qualified imports.

## 0.4.3 analytical PK precision

On 0.4.2 at `cef1cb99a48032c11c25eebf5cabca6b3c1a578b`, the widened
Decimal reference reproduces remaining-amount errors of 22 ULPs in one
binary32 case and 88 ULPs in one binary64 case. The 88 added oracle
rows qualify finite nonexact rate-time products and representable times
adjacent to the half-life crossover. All 228 rows pass the reference test
with the existing acceptance bounds. The exact subnormal and signed-zero
regressions remain in the suite. See the
[normal decay analysis](docs/analytical-pk-reference.md#normal-decay).

Five alternating runs on arm64 macOS with Rust 1.95.0 compare
`cargo bench --locked -p panacea-core --bench pk` on both revisions.
Both builds use the same harness and compiler profile. Each run measures
nine samples of 250,000 corpus iterations. The table reports medians of
run medians, with minima and maxima across all samples in ns/item.

| PK workload | 0.4.2 median [min, max] | 0.4.3 median [min, max] |
| --- | ---: | ---: |
| Ordinary evaluation | 6.88 [6.68, 8.16] | 5.06 [4.92, 7.44] |
| Binary64 normal decay, nonexact product | 5.63 [5.54, 5.89] | 5.34 [5.24, 5.46] |
| Binary32 normal decay, nonexact product | 4.58 [4.45, 4.95] | 4.07 [3.96, 4.13] |
| Zero rate or elapsed time | 1.34 [1.27, 1.40] | 1.50 [1.46, 1.58] |
| Subnormal rate-time evaluation | 31.05 [29.88, 40.52] | 30.87 [29.81, 41.29] |

Zero rate or elapsed time costs 0.16 ns more at these medians. The
subnormal ranges overlap. The model and the state each occupy 12 bytes in
binary32 and 24 bytes in binary64. The regular path uses scalar temporaries
and no heap allocation. Enabling the existing libm architecture feature
allows Eunomia's fused operation to use supported native instructions in
default-feature-free builds. Portable targets retain the libm fallback.

## 0.4.2 format compatibility

The output-path replay test fails against 0.4.1 at
`709b72554b66cc9b1223391cc1d23219ad57134b`. On the candidate a complete
ChEMBL 37 replay produces one byte-identical archive through stdout and file
output. Malformed input and a real process file-size-limit write error
preserve the prior archive, and retry replaces it with the complete revised
observation. The version-1 round-trip test checks source payload bytes,
identifier attribution, native-precision values, and unknown schema rejection.

| Gap | Evidence or exit criterion |
| --- | --- |
| Free-text assay context | ADR 0005 and the public API tests cover absent context, invalid values and full reported conditions. |
| Affinity uncertainty and assay comparability | The qualified ChEMBL adapter retains raw source records and explicit qualifiers. Cross-source comparability, batch replay, and duplicate adjudication remain separate gates. |
| Numerical qualification beyond the analytical PK reference | The 0.3.2 analytical and independent fixture checks qualify the reference arithmetic. Model calibration against independent observations remains a separate gate. |
| Atlas promotion | Atlas ADR 0056 requires a named first consumer and interface, an ownership audit, an accepted contract, and an acyclic architecture check. Generic species reaction-network laws are Prometheus's responsibility under ADR 0058. Asclepius owns biological-response laws under ADR 0028. |
| Registry distribution | The crate archive builds with Aequitas 0.5.0 and Eunomia 0.12.1 from crates.io. Registry publication and the post-publication consumer check remain separate release steps. |

## 0.4.1 import validation

Against 0.4.0 candidate `b171d53891a70085207e6d889526ee72a345357a`,
the ChEMBL 37 fixture tests reproduce acceptance of positional arrays
and incomplete qualification fields. The corrected validator uses one
map-based typed decoder per record and keeps the raw JSON borrowed. Tests
exercise both import and archive reload, malformed and duplicate projected
fields, the complete version-1 fixture, and native concentration values.
Duplicate resolution across observations remains part of the 0.4.2 replay
contract.

Three alternating release benchmark pairs on arm64 macOS with Rust 1.95.0
used the 0.4.0 ChEMBL note and archive workloads with the same build settings.
Cached projection measured 3.73 ns median on each revision. Both revisions
use 256-byte binary32 and 280-byte binary64 handles and write 35,523-byte
archives. Import medians were 152.32 µs on the baseline and 115.71 µs on the
candidate. Reload medians were 111.48 and 125.00 µs. The sample ranges
overlapped substantially for import and reload. This run establishes no
throughput difference for either operation.

Atlas main at `3c967cc7559e3f565404d0986ac2a71e1e14cea2` has no Panacea
gitlink. Registration under ADR 0056 still requires a reviewed ownership
boundary, named first consumer and integration surface, and a committed
cross-package cycle check.

## 0.4.0 ChEMBL qualification

The real ChEMBL 37 fixture exercised source-to-affinity-to-file round trips in
binary32 and binary64. Its standardized 18,100 nM converts to 0.0181 mol/m³
before rounding. The native unit conversion uses one coherent scale.
The source's potential-duplicate flag, assay taxonomy, target taxonomy, and
original value remain visible. Unknown conditions stay absent in the typed view.
The negative cases check identity joins, variant and interval eligibility,
scalar bounds, archive version, and a write to a read-only file.
See the [qualification contract](docs/adr/0007-chembl-evidence-snapshots.md)
and [fixture attribution](crates/panacea-core/tests/fixtures/chembl37/README.md).

The release benchmark used Rust 1.95.0 on arm64 macOS with
`cargo bench --locked -p panacea-core --features chembl --bench chembl`.
Three baseline/candidate pairs use the same inputs and build settings.
Times are medians of run medians, with minima and maxima across all
27 samples per workload. Each sample imports, reloads or writes 5,000
snapshots, or reads a cached affinity 250,000 times. The writer reuses a buffer.

| Workload | Median [min, max] ns/item |
| --- | ---: |
| Source import | 64655.37 [64115.24, 93763.75] |
| Snapshot reload | 64732.00 [64298.46, 67234.46] |
| Cached affinity projection | 3.59 [3.50, 3.89] |
| Cached projection with a 4 KiB blank source note | 3.55 [3.47, 3.74] |
| Snapshot write to a reused buffer | 361.25 [348.90, 372.98] |

The initial ingestion revision `f93abba791e4df30d36f45f2302ad21be0ebd109`
scanned the blank note on every projection, measuring 1980.14
[1878.55, 2768.51] ns/item for that workload. The validated view now resolves
note presence once on import or reload. Projection time is independent of source
note length, and the snapshot still preserves the original field.

The handle occupies 256 bytes in binary32 and 280 bytes in binary64.
On reload both borrow the four source records from the 35,523-byte archive.
Unescaped assay description text borrows the source. The archived size
includes original target annotations.

## 0.3.2 PK qualification

The closed-form oracle and rounding argument are documented in the
[analytical reference](docs/analytical-pk-reference.md#rate-time-underflow).
The Decimal corpus covers 54 cases in each native precision, and the
subnormal lattice test checks 129 rates per precision. The original draft
reproduces the two midpoint failures. The qualified path preserves
positive-time tie direction and zero-time ties-to-even division.

The subsequent late-decay fix merged at
`48dd06438023401751d3cf61f0ecd96e70564006` and expands the corpus to 70
cases per precision. An independent run reproduced an 11-ULP binary32
difference on the preceding source revision. The same corpus passes on the
new baseline, with finite late-concentration recovery and mass balance
checked against the Decimal reference.

Benchmarked the same workload against 0.3.1 at
`069fbe2ef1d78e37f4f06b368f6b5813887370df` and 0.3.2 on arm64 macOS,
Rust 1.95.0, with `cargo bench --locked -p panacea-core --bench pk`.
Five pairs alternate baseline and candidate. Each run reports nine samples
of 250,000 corpus iterations. Times are medians of run medians and observed
sample ranges in ns/item.

| PK workload | 0.3.1 median [min, max] | 0.3.2 median [min, max] |
| --- | ---: | ---: |
| Ordinary evaluation | 7.77 [7.40, 8.58] | 7.30 [6.55, 7.69] |
| Zero rate or elapsed time | 5.24 [4.97, 5.57] | 1.43 [1.35, 1.63] |
| Subnormal rate-time evaluation | 8.81 [8.56, 9.18] | 32.04 [30.78, 33.27] |

The ordinary ranges overlap. The zero-rate path omits the transcendental
calls. The slower underflow path performs exact integer arithmetic with a
24-byte product on the stack. The model and result each occupy 12 bytes
in binary32 and 24 bytes in binary64.

## 0.3.1 validation qualification

The benchmark and corpus tests use the same fixed inputs for ChEMBL,
InChIKey and UniProt identifiers, assay metadata, and assay conditions.
The corpus checks exact fields and the first failing condition when several
fields are invalid. Exhaustively mutating each InChIKey position over ASCII
checks the fixed delimiter and uppercase letter classes. Existing property
tests continue to compare canonical decimal parsing and Unicode blank text
against independent checks.

Build and run the same harness at the v0.3.0 source revision
`7a040082a6fb2796a8aea9cb81cb7f27fdc82b83` and at v0.3.1 using
`cargo bench --locked -p panacea-core --bench validation`. For the baseline,
copy the current benchmark and `tests/common/validation_corpus.rs` into the
baseline checkout before running. The figures below use Rust 1.95.0 on
arm64 macOS with Cargo's default bench profile. Five paired runs alternate
baseline and candidate. Each run takes nine samples of 250,000 corpus
iterations. The table reports the median of run medians and the overall
observed sample range in nanoseconds per item.

| Workload | 0.3.0 median [min, max] | 0.3.1 median [min, max] |
| --- | ---: | ---: |
| ChEMBL accession | 4.57 [4.21, 4.85] | 4.28 [4.19, 4.58] |
| InChIKey | 2.05 [1.98, 2.15] | 1.60 [1.57, 1.69] |
| UniProt accession | 6.50 [6.06, 7.22] | 4.03 [3.61, 4.31] |
| UniProt parse and read | 6.45 [5.86, 6.77] | 5.17 [4.80, 5.89] |
| UniProt lookup | 0.48 [0.48, 0.52] | 4.17 [3.65, 4.92] |
| Assay metadata | 3.98 [3.70, 4.74] | 3.75 [3.54, 4.26] |
| Assay conditions | 11.03 [10.78, 11.80] | 10.59 [10.27, 11.01] |

Reading an already-parsed accession now pays for safe UTF-8 validation.
The combined parse-and-read benchmark improves. ChEMBL and assay timings
have overlapping observed ranges, so they establish no clear speedup from
this run.

| Storage | 0.3.0 bytes | 0.3.1 bytes |
| --- | ---: | ---: |
| Protein identity | 24 | 16 |
| Single precision, inline record | 248 | 240 |
| Single precision, record with shared assay | 104 | 96 |
| Single precision, shared assay context | 152 | 152 |
| Double precision, inline record | 304 | 296 |
| Double precision, record with shared assay | 128 | 120 |
| Double precision, shared assay context | 184 | 184 |

For one assay with 1,000 records, shared storage is the record size times
1,000 plus one context. It falls from 104,152 to 96,152 bytes in single
precision and from 128,184 to 120,184 bytes in double precision. These
layout measurements exclude data behind borrowed strings and slices.

## Validation measurements

Rust 1.95.0 on arm64 macOS, using the same release benchmark against v0.2.0
at `407640ffaf0fbad8a64b936e2fe86357a10f21cf` and the v0.3.0 implementation.
Values are medians of three interleaved runs. Each run reports the median
of nine samples.

| Workload | v0.2.0 ns/item | v0.3.0 ns/item |
| --- | ---: | ---: |
| ChEMBL accession | 7.32 | 5.66 |
| UniProt accession | 7.24 | 6.18 |
| Assay metadata | 7.84 | 4.97 |

The double-precision inline affinity record grows from 272 to 304 bytes to
carry qualifiers. Each record using a shared assay occupies 128 bytes, with
one 184-byte context per group. These figures are layout measurements on the
benchmark target and exclude storage behind borrowed strings and slices.
