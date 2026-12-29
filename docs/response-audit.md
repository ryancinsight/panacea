# Response qualification · 0.7 series

See the [current response dependencies](direct-response.md#response-dependencies)
for the locked versions. The results below describe their original test environments.

## 0.7.0-alpha.23 · registry providers

[PR 81](https://github.com/ryancinsight/panacea/pull/81) moved both response paths
from Asclepius 0.9.0 ([alpha.20](https://github.com/ryancinsight/panacea/pull/73))
to 0.10.0. The published [Hill](bounded-exposure.md) and
[composition](joint-exposure.md) source files are byte-identical across those
versions. The workspace tests passed with Eunomia 0.14.1, including the panel,
interval and course checks. See the [separate consumer result](../gap_audit.md#070-alpha23--registry-resolution).

## 0.7.0-alpha.18 · observed and modeled Bliss parity

[Issue 54](https://github.com/ryancinsight/panacea/issues/54) spans
two baselines. On [3754186](https://github.com/ryancinsight/panacea/commit/3754186277cd8cd06bea43377efdec1ce8d42d78)
the original tests pass because they expect the core error for two least
subnormals and a control. Replaying the corrected assertions on that
source fails with `UnresolvedPositiveResponse`. For binary32 effects
(1e−6, 0, 3e−6) core gives 3.993511e−6 against 3.9999973e−6 from the
[exact rational reference](bliss-response.md#independent-verification).
The adapter matches the reference. On [d53b31e](https://github.com/ryancinsight/panacea/commit/d53b31eb5ac17e69b734ad6737f0266d252a90de)
both routes already pass after [PR 66](https://github.com/ryancinsight/panacea/pull/66).
The remaining duplication was in the observed-panel traversal.

The shared fold passes all six issue fixtures and both orders of the
integer-count pairs in binary32 and binary64. The latter compare the
course sample, both interval corners and both panel calls on the same
represented monotherapies. The core test distinguishes ordered rounding
at a tie and its neighbors. Evidence errors retain their record indices.

A clean Rust 1.95 release consumer resolved the Git revisions of both
Panacea crates with registry Asclepius 0.6.0 and Eunomia 0.13.5. The
workspace locks Eunomia 0.13.2. On each revision, measure both public
panel calls together inside a `stats_alloc` 0.1.10 region after building
the records. Both alpha.17 and alpha.18 requested zero allocations.
The native results agreed across calls and revisions.

For each precision, form every ordered triple from 0, q, 2q, the least
normal and its two neighbors, ε/2 and its two neighbors, 1e−17, 1e−12,
1e−9, 1e−6, 3e−6, 1e−3, 0.5, the predecessor of 1 and 1. Add all six
issue examples with zero padding, giving 18³ + 6 = 5,838 cases.
Compare the results with one minus the exact survival product using Python
`Fraction` on represented values. All results satisfy the derived
$2\epsilon y + q$ absolute bound. The table distinguishes this guarantee
from rounding the entire expression once.

| Precision | Equal to one final rounding | Maximum relative error for positive unions |
| --- | ---: | ---: |
| binary32 | 5,610 / 5,838 | 1.192093e−7 |
| binary64 | 5,485 / 5,838 | 2.220446e−16 |

## 0.7.0-alpha.17 · provider cohort

In alpha.17, core and the response adapter shared Asclepius 0.6 on
Aequitas 0.11, Eunomia 0.13 and Horae 0.6. With two least positive
subnormal effects and one zero, the registry panel method returned
`UnresolvedPositiveResponse` on Asclepius 0.5. It now returns twice
the least positive value, matching the fused adapter in both precisions.
Eunomia 0.13 rounds unit conversions once against the exact coefficient,
so single-precision 18 100 nM stores the correctly rounded 0.0181 mol/m³,
one ulp above the previous double rounding. The direct adapter passes the
fit's quantities unchanged; no unit bridge remains. The published
Asclepius 0.6 Hill law reports through `ResponseError<T>`: the three
invalid concentrations (-1, NaN, +inf) that returned `HillError::Exposure`
now return `InvalidValue` of kind `HillObservation`, constraint
`FiniteNonNegative`, with the rejected scalar; the squared response at
1/MAX that returned `HillError::UnresolvedPositive` now returns
`UnresolvedPositive { kind: Probability }` in both precisions.

## 0.7.0-alpha.16 · input and assay identity

On alpha.15, `ResponseScenarios::new` accepted two schedules separated
by one minute with equal offsets. It now returns `ClockMismatch` at
scenario 1 in both precisions. The shared-slice test accepts signed
zero origins and rejects an origin one representable step above zero.
The two frequency assignment examples compiled on alpha.15. Both now
fail type checking. The independent kinetic rate and typed concentration
product still run on the same data. The one checked SI conversion module
remains the only bridge to the response provider.

[Return to the gap audit](../gap_audit.md)

## 0.7.0-alpha.15 precision and sampling

[Issue 54](https://github.com/ryancinsight/panacea/issues/54) reproduces
on alpha.14 with one positive least subnormal among controls. The core
reported unresolved response. Both public methods now return that input
exactly in all three positions. At alpha.15 only the fused adapter
resolved two positive subnormals. The [provider release](https://github.com/ryancinsight/asclepius/pull/157)
was then on hold. No alternate response law was added.

[Issue 55](https://github.com/ryancinsight/panacea/issues/55) now has a
[typed clock](response-course.md#projecting-a-sampling-clock). Reuse its
projected buffer. Course identity across independently projected clocks
and semantic turnover units remain open.

### Portable timing

Apple M4 Max, Rust 1.97 release. Link [alpha.13](https://github.com/ryancinsight/panacea/commit/8f06d32a8ce913584c7e4601f640dc301b03344f),
[alpha.14](https://github.com/ryancinsight/panacea/commit/1301624ad6b40bbb9ce98d7c7b1e4e599a58bf4a)
and the candidate in one consumer. Use the same benchmark fixture and
batch size as below. Rotate all six queries and reverse successive pairs.
After two warmup batches take the median of 24 costs in ns per sample.
Check bits for native decline, bounds and offsets plus scenario and indices.
All median allocation counts and requested bytes are zero. D and C are
the direct and globally budgeted cooperative queries, respectively.

| Precision | W | 13 D | 13 C | 14 D | 14 C | 15 D | 15 C |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| binary32 | 8 | 86.51 | 90.08 | 87.38 | 91.91 | 82.90 | 87.86 |
| binary32 | 32 | 84.92 | 89.13 | 86.12 | 90.08 | 81.92 | 86.75 |
| binary32 | 128 | 84.32 | 88.38 | 85.46 | 89.43 | 81.97 | 86.25 |
| binary32 | 4097 | 83.67 | 86.03 | 85.21 | 86.00 | 82.02 | 83.96 |
| binary64 | 8 | 106.41 | 107.86 | 105.09 | 108.80 | 101.25 | 106.39 |
| binary64 | 32 | 104.77 | 105.59 | 103.32 | 106.88 | 100.55 | 105.59 |
| binary64 | 128 | 104.73 | 106.06 | 102.57 | 105.73 | 100.45 | 104.75 |
| binary64 | 4097 | 104.71 | 104.33 | 102.52 | 104.73 | 100.51 | 103.00 |

The direct binary32 path recovers the measured alpha.14 loss at all
four widths. Retaining one prefix per active path removes the synchronous
per-sample terminal check. Caching larger curve records and forcing
prediction inlining did not consistently help, so neither change ships.
Small timing differences may reflect code placement or machine load.

The intermittent output-handle warning also occurred on the baseline
under nextest 0.9.143. The [0.9.145 fix](https://github.com/nextest-rs/nextest/releases/tag/cargo-nextest-0.9.145)
prevents concurrent macOS test processes inheriting sibling capture pipes.
Nextest 0.9.152 passed 32 parallel stress rounds without a leak report.
The repository recommends the fixed version and keeps the timeout intact.

## 0.7.0-alpha.14 ordered scenario stages

For each of 256 seeded sets in each precision, compare all six windows
against exhaustive rational outcome counts. The four stages match the
portable result across all 3,072 windows. Additional tests cover capacity
one through excess capacity, signed zero clocks, tied winners, independent
bounds and failures in two paths where the later path fails earlier in
time. Poll a local query with and without a budget boundary, observe its
wake, drop it and restart. Require the scheduled future to implement Send.

### Paired timing and memory

Apple M4 Max, Rust 1.97 release. One standalone consumer links
[alpha.13](https://github.com/ryancinsight/panacea/commit/8f06d32a8ce913584c7e4601f640dc301b03344f)
and this implementation. The [benchmark](../crates/panacea-response/benches/decline.rs)
uses the same two agents, three paths, four widths W and budget of 64.
The standalone run rotates eight queries and reverses each paired trial.
After two warmup trials, report the median of 20 batch costs in ns per
scenario sample. Each batch executes
floor(125000 / (3W)) + 1 queries. Before timing, check identical bits for
all three responses and both offsets, plus indices and scenario identity.
D and C denote direct and cooperative queries.

| Precision | W | Prior D | Prior C | D | C | Inline | Scoped | Local | Scheduled |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| binary32 | 8 | 84.82 | 88.46 | 85.78 | 88.30 | 86.23 | 303.52 | 116.87 | 657.74 |
| binary32 | 32 | 82.93 | 86.81 | 84.06 | 87.17 | 84.09 | 115.13 | 104.01 | 169.09 |
| binary32 | 128 | 82.50 | 86.39 | 83.78 | 86.61 | 83.25 | 40.85 | 102.41 | 113.93 |
| binary32 | 4097 | 81.22 | 85.35 | 82.83 | 83.92 | 82.89 | 29.58 | 99.60 | 56.07 |
| binary64 | 8 | 104.71 | 105.57 | 102.92 | 104.31 | 102.40 | 320.97 | 135.51 | 712.94 |
| binary64 | 32 | 103.34 | 104.60 | 101.58 | 102.93 | 101.14 | 128.56 | 124.60 | 184.61 |
| binary64 | 128 | 101.88 | 103.25 | 100.12 | 100.71 | 99.33 | 49.40 | 113.33 | 123.45 |
| binary64 | 4097 | 101.29 | 101.58 | 99.94 | 99.66 | 99.28 | 35.42 | 108.79 | 61.31 |

At W = 4097 scoped execution takes about 35–36% of prior direct time
and scheduled execution takes 61–69%. Both are slower at W = 8.
Direct binary32 costs 1.1–2.0% more and direct binary64 costs 1.3–1.8%
less than the prior implementation. These small differences can include
code layout and timing noise. No portable speedup is assumed.

A process-wide counting allocator measures cumulative requests during
timed batches, including workers. These figures exclude setup and do
not measure peak resident memory. At W = 4097 the median requested bytes
per query, rounded to whole bytes, are 0 for both portable drivers and
inline, 928/992 for scoped, 2160/3040 for local and 19526/36784 for
scheduled (binary32/binary64). Only scheduled owns a shared copy of
W − 1 offsets. Executor activity can vary between runs. These measurements
do not characterize contention or other machines.

## 0.7.0-alpha.13 Moirai streaming

Both [drivers](window-decline.md#moirai-integration) preserve scenario,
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
and the migration in one binary. Use the [benchmark](../crates/panacea-response/benches/decline.rs)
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

The [streaming scan](window-decline.md) matches exhaustive pairs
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

[Within-path subtraction](paired-change.md) retains scenario identity
and fails on either unresolved endpoint. The independent count oracle
covers 256 sets per precision. Reusing the origin at both endpoints
or taking the destination from the first path for every row each breaks
the generated reference, crossing and late-failure tests. Continuous
boxes require an explicit product domain and calibrated levels for the
coverage guarantee. No PK parameter or fit uncertainty is inferred.

[Provider parity](https://github.com/ryancinsight/panacea/issues/54)
gained a fused observed-panel entry point. The registry method remained
on Asclepius 0.5.0. The [0.6 release plan](https://github.com/ryancinsight/asclepius/actions/runs/48943575136)
then selected the 0.5.0 cohort and the adapter required unindexed Coeus
0.16 crates. Alpha.17 removed the Git provider.

[Unit typing](https://github.com/ryancinsight/panacea/issues/55) now
uses one scale-checked bridge with Eunomia 0.12.2 across both versions.
The public schedule still accepts durations. Callers establish the
shared origin. Aequitas supplies the catalytic activity concentration
dimension but the turnover estimate still uses Frequency until a
semantic rate type and migration are available.

## 0.7.0-alpha.10 matched exposure scenarios

[Crossing trajectories](matched-scenarios.md) distinguish attainable
paths from a sequence of pointwise maxima. Exact outcome counts check
256 seeded sets in each precision. Binding every ID to the first course
fails all four adapter tests. Silently skipping a failed row or replacing
the first witness on a tie each fails the late-failure test.

Only declared joint alternatives contribute. The course uses the fused response adapter for
small effects. [Core provider parity](https://github.com/ryancinsight/panacea/issues/54)
and [clock and unit typing](https://github.com/ryancinsight/panacea/issues/55)
were open at alpha.10. Offsets must refer to a common origin established by the caller.

## 0.7.0-alpha.9 time-indexed response

The [fixed-fit course](response-course.md) replays 21 MoBi times
and 256 seeded schedules per precision. A third tracer checks agreement
with the joint interval API. Replacing elapsed time with the sample index
fails four tests. Treating an underflowed concentration as a control fails
one. Dropping subsequent agents from the combination fails three.

The course uses simultaneous inputs and point PK parameters. It predicts
separate assay responses without carrying biological state between times.
The scenario iterator above retains whole-course identity.

## 0.7.0-alpha.8 matched exposure intervals

[Joint propagation](joint-exposure.md) checks 256 seeded pairs of
feasible regions per precision against disjoint outcome counts. Replacing
the region list with the full marginal product fails three tests. Removing
the composition allowance fails the tiny-effect and halfway tests.
The adapter streams regions and preserves the shared assay and exposure
records. Unresolved feasible endpoints fail the entire prediction.

The domain is a finite union of closed boxes. Curved constraints require
an explicit covering or discrete scenarios. No joint probability or
temporal dependence follows from marginal confidence levels.

## 0.7.0-alpha.7 bounded exposure uncertainty

[Endpoint verification](bounded-exposure.md) checks 256 seeded intervals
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

The [direct reference](direct-response.md) verifies two single-agent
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

The [response reference](bliss-response.md) couples matched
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

The [initial-rate reference](enzyme-initial-rate.md) defines the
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

The [uptake reference](saturable-uptake.md) specifies zero-trans initial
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

The [competitive inhibition reference](competitive-inhibition.md)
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

The [equilibrium-binding reference](equilibrium-binding.md) states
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
