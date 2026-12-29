# Checklist · 0.7.0-alpha.23

Source baseline [0.7.0-alpha.22](https://github.com/ryancinsight/panacea/commit/fe356cd4891708bbf23453ee7163cb571d7450e2).

- [x] [patch] Align the [issue 79](https://github.com/ryancinsight/panacea/issues/79)
  providers in [PR 81](https://github.com/ryancinsight/panacea/pull/81) and verify the
  [response sources](docs/response-audit.md#070-alpha23--registry-providers).
- [x] [patch] Reproduce the alpha.22 conflict and [check the published core](verification/registry_consumer.py)
  with all three features and a fresh consumer lockfile. Verify that the graph
  resolves one Eunomia version and excludes Prometheus.

## 0.7.0-alpha.22

Source baseline [0.7.0-alpha.21](https://github.com/ryancinsight/panacea/commit/1fa3aa8dc5cfff7a59b7a21f64cb5e211e3a9823).

- [x] [patch] Check the [Eunomia update](https://github.com/ryancinsight/panacea/pull/78)
  against the lockfile and verify the [response](docs/direct-response.md#response-dependencies)
  and [compartment](docs/adr/0008-compartment-balances.md#verification-and-distribution)
  source links against registry archives.
- [x] [patch] Compare [fresh and locked registry resolution](gap_audit.md#070-alpha22--registry-resolution)
  for the published core. See [issue 79](https://github.com/ryancinsight/panacea/issues/79).

## 0.7.0-alpha.21

Source baseline [0.7.0-alpha.20](https://github.com/ryancinsight/panacea/commit/0d6d4d3f032eb9c0364cdf31ddec9debdf473311).

- [x] [minor] Bound the longest run of consecutive scheduled readouts
  at or above a declared response threshold within each scenario.
  See [threshold-run reference](docs/threshold-run.md).

## 0.7.0-alpha.20

- [x] [patch] Document the [response dependencies](docs/direct-response.md#response-dependencies)
  introduced by [PR 73](https://github.com/ryancinsight/panacea/pull/73)
  and verify the Hill and Bliss source links against the registry archive.

## 0.7.0-alpha.19

Source baseline [0.7.0-alpha.18](https://github.com/ryancinsight/panacea/commit/e51ce936ab22106812524e95b531f7873cb183f9).

- [x] [minor] Type absorption and elimination constants as Aequitas
  `FirstOrderRateConstant` and pass oral `k_a`/`k_e` through `OralRates`.
  [Issue 63](https://github.com/ryancinsight/panacea/issues/63).

## 0.7.0-alpha.18

Source baseline [0.7.0-alpha.17](https://github.com/ryancinsight/panacea/commit/d53b31eb5ac17e69b734ad6737f0266d252a90de).

- [x] [patch] Complete [Bliss parity](https://github.com/ryancinsight/panacea/issues/54)
  through one observed-panel fold with constant scratch space. Check
  binary32 and binary64 against exact products and integer counts through
  both panel calls, course samples and interval corners.

## 0.7.0-alpha.17

Source baseline [0.7.0-alpha.16](https://github.com/ryancinsight/panacea/commit/16ae437c045ddc80929ffc63c532b217b6a8a9c2).

## Provider cohort

- [x] [minor] Require Eunomia 0.13, Aequitas 0.11, Horae 0.6 and one
  Asclepius 0.6 in core and the response adapter. Remove the unit bridge.
- [x] [patch] Re-pin registry Bliss subnormal unions and single-precision
  ChEMBL unit conversions to the corrected provider results.
- [x] [minor] Port the direct adapter to the published Asclepius 0.6
  `Hill<T, MolarConcentration>` and `HillSlope`, and report one
  `InvalidValue<T>`/`ResponseError<T>` family in direct, interval and
  course errors.
- [x] [patch] Regenerate the lockfile from crates.io on Asclepius 0.6.0,
  Horae 0.6.0 and the Eunomia 0.13.1 floor.
- [x] [patch] Move the compartment verification consumer to a Prometheus
  revision on the same cohort.

## 0.7.0-alpha.16

Source baseline [0.7.0-alpha.15](https://github.com/ryancinsight/panacea/commit/8472581eccfab6b7350eadb5bb7031f7b509d4ae).

## Precision and sampling

- [x] [minor] Project typed Horae instants once into caller-owned offsets.
  Check collisions, overflow, atomic failure and shifted-clock predictions.
- [x] [patch] Retain a single positive effect exactly after full validation.
- [x] [patch] Verify directed rounding and compare the allocation-free
  Moirai folds against alpha.13 and alpha.14.
- [x] [minor] Check [input and turnover identity](https://github.com/ryancinsight/panacea/issues/55)
  across scenarios, estimates and uncertainties. Keep one typed SI bridge.
- [ ] [minor] Adopt the upstream turnover tag when the registry cohort
  supports typed multiplication by the assay concentration.

## 0.7.0-alpha.14

Source baseline [0.7.0-alpha.13](https://github.com/ryancinsight/panacea/commit/8f06d32a8ce913584c7e4601f640dc301b03344f).

## Ordered scenario stages

- [x] [minor] Apply Moirai inline, scoped, local and scheduled policies to
  maximum decline with a bounded count of independent scenarios.
- [x] [patch] Preserve original witnesses, endpoint bounds, failure order
  and clock signs. Exercise suspension, drop, restart and worker transfer.
- [x] [patch] Compare throughput and allocations with alpha.13 in both
  precisions and retain the portable default.

## 0.7.0-alpha.13

Source baseline [0.7.0-alpha.12](https://github.com/ryancinsight/panacea/commit/4f59141f380690375c2b7b64efadc6da55d0e667).

## Moirai streaming

- [x] [minor] Drive maximum decline with one [ordered transition](docs/window-decline.md#moirai-integration)
  for direct and cooperative evaluation.
- [x] [patch] Check wake counts, first errors, path boundaries, positive
  zero and the native subnormal spacing in both precisions.
- [x] [patch] Compare public results, allocations and release timing with
  alpha.12. Include a repeatable benchmark for both drivers.

## 0.7.0-alpha.12

Source baseline [0.7.0-alpha.11](https://github.com/ryancinsight/panacea/commit/2edaa4ae35e1000805573a07741849148d4cd7e8).

## Maximum decline over scheduled offsets

- [x] [minor] Bound the [maximum decline](docs/window-decline.md)
  within complete named paths and retain the attaining sample pair.
- [x] [minor] Check all valid windows against exhaustive integer counts
  and paired bounds in both native precisions.
- [x] [patch] Verify repeated inputs, first witnesses, cross-scenario
  bound selection and original failure indices.

## 0.7.0-alpha.11

Source baseline [0.7.0-alpha.10](https://github.com/ryancinsight/panacea/commit/6ab3b9f3c60913a8c7293102da0aacec1a645a2e).

## Paired response change

- [x] [minor] Bound [paired changes](docs/paired-change.md) within each
  scenario and retain the first witnesses at crossings and ties.
- [x] [minor] Bound a full product of matched concentration intervals
  and propagate a conditional joint coverage floor when levels exist.
- [x] [minor] Qualify observed panels for the fused response provider.
- [x] [patch] Check the Aequitas bridge and verify native arithmetic
  against independent integer counts in both precisions.

## 0.7.0-alpha.10

Source baseline [0.7.0-alpha.9](https://github.com/ryancinsight/panacea/commit/c3e924d1f8ce32153f8f4dd8cf0b1b8c529c5e3c).

## Matched exposure uncertainty over time

- [x] [minor] Validate unique scenario IDs, evidence, ordered agent
  identities and equal sampling offsets across courses.
- [x] [minor] Preserve scenario identity on each complete trajectory
  and identify the scenarios attaining pointwise extrema.
- [x] [minor] Verify [crossings and containment](docs/matched-scenarios.md)
  against independent rational references in both precisions.

## 0.7.0-alpha.9 time-indexed response

Source baseline [0.7.0-alpha.8](https://github.com/ryancinsight/panacea/commit/ba6d6876d37def10b9becab56f4755e8ddb390e0).

- [x] [minor] Validate the elapsed-time schedule and tracer evidence
  before coupling fixed PK models to assay fits.
- [x] [minor] Stream direct and independent responses with sample and
  agent diagnostics for unresolved predictions.
- [x] [minor] Verify [trajectories](docs/response-course.md) against
  MoBi and independent rational outcome counts in both precisions.

## 0.7.0-alpha.8 matched exposure intervals

Source baseline [0.7.0-alpha.7](https://github.com/ryancinsight/panacea/commit/85c63d2175f56f79639ed58f03a4259e8b66b238).

- [x] [minor] Validate distinct agents, shared assay and the declared
  joint domain before evaluating any response.
- [x] [minor] Enclose independent combination response over feasible
  regions with indexed errors and borrowed provenance.
- [x] [minor] Verify [containment](docs/joint-exposure.md) against exact
  disjoint outcome counts in both precisions.

## 0.7.0-alpha.7 bounded exposure uncertainty

Source baseline [0.7.0-alpha.6](https://github.com/ryancinsight/panacea/commit/8271368675d8464dc036c9eb2f8ce7a61718c853).

- [x] [minor] Qualify closed exposure intervals, source and agent identity.
- [x] [minor] Preserve the fixed fit and endpoint predictions and identify
  the failing endpoint on loss of numerical resolution.
- [x] [minor] Check [containment](docs/bounded-exposure.md) against exact
  rational endpoints and interior samples in both precisions.

## 0.7.0-alpha.6 direct concentration response

Source baseline [0.7.0-alpha.5](https://github.com/ryancinsight/panacea/commit/41a5ca20b12ce3afdb3b52081a106ddf178e0779).

### Direct concentration response

- [x] [minor] Qualify functional EC50 fits with assay, uncertainty and
  per-parameter evidence in panacea-core.
- [x] [minor] Evaluate [direct response](docs/direct-response.md) through
  the pinned Asclepius provider in panacea-response.
- [x] [minor] Replay two curves and their Bliss prediction in binary32
  and binary64, including invalid inputs and unresolved effects.

## 0.7.0-alpha.5 response coupling

Source baseline [0.7.0-alpha.4](https://github.com/ryancinsight/panacea/commit/0454e0902bbdcc2893e802d9a3590455d9a024e5).

### Pharmacodynamic response coupling

- [x] [minor] Borrow matched monotherapy effects with typed exposures,
  shared functional assay provenance and explicit evidence status.
- [x] [minor] Use the published Asclepius provider for the
  [independent cell-kill response](docs/bliss-response.md).
- [x] [minor] Verify published examples, independent software outputs,
  exact three-agent counts and loss-of-resolution diagnostics.

## 0.7.0-alpha.4 enzyme initial-rate kinetics

Source baseline [0.7.0-alpha.3](https://github.com/ryancinsight/panacea/commit/8dd7842d67854d060e8d4cc80d4f1f94e70b460b).

### Enzyme initial-rate kinetics

- [x] [minor] Qualify point K_m and enzyme-normalized k_cat parameters
  from one enzyme-activity assay.
- [x] [minor] Evaluate a typed concentration rate, preserving representable
  concentrations and rates across premature overflow and underflow.
- [x] [minor] Replay [published human DPP4 turnover](docs/enzyme-initial-rate.md),
  verify integer ratios, and reject invalid inputs and final overflow.

## 0.7.0-alpha.3 saturable transporter uptake

Source baseline [0.7.0-alpha.2](https://github.com/ryancinsight/panacea/commit/45815b5f0cb39de3129bce9ed22242be4be9c5e5).

### Saturable transporter uptake

- [x] [minor] Qualify one point K_m and a typed specimen-normalized
  capacity from the same uptake assay.
- [x] [minor] Share the scaled one-site flux with brain efflux and
  preserve the signed amount balance through Horae.
- [x] [minor] Verify [human GLUT1 reference predictions](docs/saturable-uptake.md),
  independent integer ratios, native scalar limits and invalid evidence.

## 0.7.0-alpha.2 competitive enzyme inhibition

Source baseline [0.7.0-alpha.1](https://github.com/ryancinsight/panacea/commit/2e9e9f4ecf979edd24a637cfc7c4c6346d84b088).

### Competitive enzyme inhibition

- [x] [minor] Pair positive point K_i and K_m evidence with a matching
  target and substrate and explicit competitive mode.
- [x] [minor] Verify separate remaining and inhibited rate fractions
  across native range limits and rounding boundaries.
- [x] [minor] Replay the published DPP4 parameters and verify independent
  integer ratios and typed diagnostics. See the
  [inhibition reference](docs/competitive-inhibition.md).

## 0.7.0-alpha.1 equilibrium target engagement

Source baseline [0.6.2](https://github.com/ryancinsight/panacea/commit/931c39196c7360394d0431c97bf034f0bc79f3ac).

### Single-site equilibrium target engagement

- [x] [minor] Admit validated point K_d evidence and reject censored and
  incompatible assay endpoints with typed errors.
- [x] [minor] Evaluate bounded occupancy from a site-specific free ligand
  concentration and retain source, assay, uncertainty and identity by reference.
- [x] [minor] Verify [the measured K_d replay](docs/equilibrium-binding.md)
  and independent boundary and integer-ratio cases in binary32 and binary64.

## 0.6.2 reference interoperability

Source baseline [0.6.1](https://github.com/ryancinsight/panacea/commit/582ec811eef57d12c26cb550283ce8bf379d0ab4).

### Reference interoperability

- [x] [patch] Capture both paths in the upstream MoBi model using the
  pinned OSP release and verify byte agreement at two CVODES tolerances.
- [x] [patch] Map minutes, inverse minutes, litres and micromoles, and
  compare amounts and concentrations at all 21 checkpoints in both native precisions.
- [x] [patch] Verify the analytical conservation law, explain the export
  residuals, and document [reproduction](docs/mobi-reference.md).
- [x] [patch] Update the ChEMBL Serde floor and lock to an available release.

## 0.6.1 exposure and balance

Source baseline [v0.6.0](https://github.com/ryancinsight/panacea/tree/v0.6.0).

### Exposure and balance

- [x] [patch] Qualify constant exposure and zero free concentration through
  Horae with nonzero starting histories, split steps, and a fresh workspace.
- [x] [patch] Check zero and complete yield, intermediate yield, and zero
  metabolite clearance against [exact discrete balances](docs/metabolite-accounting-reference.md#exposure-and-balance-limits).
- [x] [patch] Verify typed observations, positivity and cumulative
  monotonicity at each routing checkpoint in binary32 and binary64.

## 0.6.0 source and release qualification

Source baseline [0.6.0-rc.1](https://github.com/ryancinsight/panacea/commit/60105580e94f75999a9e6b7671ef0362b46ba612).

## Independent PBPK comparison

- [x] [minor] Verify the coupled parent and metabolite path against a concentration-state matrix exponential.
- [x] [minor] Verify passive transfer and competition against the separated nonlinear barrier equation in both transfer directions.
- [x] [minor] Replay the documented checkpoints, typed exposures, conserved tracer ledger and grid refinement through Horae.
- [x] [minor] Verify the release candidate archive from the [checked RC revision](https://github.com/ryancinsight/panacea/pull/40) in a standalone Rust 1.95 consumer.
- [x] [minor] Verify [tag CI](https://github.com/ryancinsight/panacea/actions/runs/48174563596), the [published 0.6.0 archive](https://crates.io/crates/panacea-core/0.6.0), and a fresh registry consumer.

## 0.6.0-alpha.3 primary metabolite accounting

- [x] [minor] Route a typed molar yield from parent removal to one circulating metabolite and project unconverted parent loss.
- [x] [minor] Verify the joint ledger, unbound metabolite exposure, yield endpoints, numerical range, and the analytical and discrete reference trajectories.

## 0.6.0-alpha.2 free brain exposure and barrier competition

- [x] [minor] Compose the oral ledger with passive exchange and competitive efflux, using typed quantities and a fixed-size Horae state.
- [x] [minor] Verify signed transfer, donor boundaries, range handling, and the passive trajectory and exposure against independent references.

## 0.6.0-alpha.1 first-order absorption and exposure

- [x] [minor] Define the amount balance and typed unbound plasma exposure. Reuse the scaled product and quotient and the Horae stepping interface.
- [x] [minor] Verify exact dyadic steps, independent RK4 trajectories, and invalid-state and representability boundaries in binary32 and binary64.

## 0.5.2 integration and registry qualification

Source baseline: [0.5.1 at `1915af41554b5ac0c54c4400eb46c17deb8c1918`](https://github.com/ryancinsight/panacea/tree/v0.5.1).

- [x] [patch] Check RK4 refinement at three resolutions against the analytical and exact discrete trajectories in both native precisions.
- [x] [patch] Check stiff-mode amplification, backward Euler residual and state error bounds, and the negative-predictor error through Horae.
- [x] [patch] Raise the ChEMBL JSON dependency floor and workspace lock to `serde_json` 1.0.157.
- [x] [patch] Verify [hosted CI](https://github.com/ryancinsight/panacea/actions/runs/47937222082) on the tagged 0.5.2 revision and run the compartment example from the [published package](https://crates.io/crates/panacea-core/0.5.2) in a fresh Rust 1.95 consumer.

## 0.5.1 conservation and positivity

Source baseline: 0.5.0 at `4f62718851cded7ca7ed567f3e9394410de6ce1b`.


- [x] [patch] Compare each compartment and species with an independent integer amount balance in both native precisions, for closed and externally drained systems.
- [x] [patch] Verify the derivative sign at empty compartments and clearances adjacent to zero.
- [x] [patch] Verify the three representable steps around the forward Euler positivity limit through Horae.
- [x] [patch] Verify [hosted CI](https://github.com/ryancinsight/panacea/actions/runs/47836745581) and run the example from the [published 0.5.1 crate](https://crates.io/crates/panacea-core/0.5.1) in a fresh consumer.

## 0.5.0 compartment PK

Source baseline: 0.4.4 at `3d2b2d09f67ae2f35c737b9940673d5fb35d893e`.
The reviewed compartment stack landed at `a8d57a982b55baf2453256d0273d2ea6b02ebfc1`.

- [x] [minor] Validate fixed volumes, mapped solute transfers, and the compartment-major concentration state.
- [x] [minor] Compare the coupled Prometheus and Horae trajectory with the analytical tracer in both native precisions.
- [x] [minor] Verify external clearance, volume-weighted conservation, range boundaries, and contextual input errors.
- [x] [minor] Measure native concentration evaluation and the compact borrowed topology.
- [x] [patch] Qualify the smaller model handle and block validator against the same transport workloads.
- [x] [minor] Review and merge the six compartment slices with green hosted checks on their exact heads.
- [x] [minor] Verify [hosted CI](https://github.com/ryancinsight/panacea/actions/runs/47393698503) on the version integration revision and verify the [released package](https://crates.io/crates/panacea-core/0.5.0) from a fresh Cargo consumer.

## 0.4.4 ChEMBL import and storage

- [x] [patch] Share typed target decoding across import and replay and preserve error attribution and order.
- [x] [patch] Verify compact native-precision storage and all supported concentration relations.
- [x] [patch] Compare the same import, reload, projection, and archive workloads against the baseline.
- [x] [patch] Verify hosted CI and crate packaging on 0.4.4 merge revision `3d2b2d09f67ae2f35c737b9940673d5fb35d893e`.

## 0.4.3 analytical PK precision

- [x] [patch] Reproduce the normal-decay error with independent Decimal references.
- [x] [patch] Qualify the shared rate-time residual and complementary fractions in both native precisions, including signed zero, saturation and subnormal boundaries.
- [x] [patch] Compare throughput and storage using identical baseline and candidate workloads.
- [x] [patch] Verify hosted CI and crate packaging on 0.4.3 merge revision `ac8cfbc0989c60e786a68dca53b550743226384e`.

## 0.4.2 format compatibility

- [x] [patch] Verify the version-1 payload and exact reserialization in both native precisions.
- [x] [patch] Verify repeated replay and destination preservation on validation and write failure.
- [x] [patch] Verify hosted CI and crate packaging on 0.4.2 merge revision `cef1cb99a48032c11c25eebf5cabca6b3c1a578b`.

Patch scopes and gates live in the [roadmap](docs/ROADMAP.md).

## 0.4.1 import validation

- [x] [patch] Reject positional source records, target components and snapshot envelopes.
- [x] [patch] Qualify duplicate and malformed projected members with source attribution, and reject missing interval, text and variant fields on both entry points.
- [x] [patch] Preserve version-1 archives from complete source captures, typed values in both native precisions and borrowed source storage.
- [x] [patch] Verify hosted CI and crate packaging on 0.4.1 merge revision `709b72554b66cc9b1223391cc1d23219ad57134b`.

## 0.4.0 evidence ingestion

The 0.4.0 candidate includes the late-decay qualification from 0.3.2 at
`48dd06438023401751d3cf61f0ecd96e70564006`.

- [x] [minor] Qualify one ChEMBL literature binding observation and verify its release, document, assay, molecule, and target identities.
- [x] [minor] Preserve the reported value, unit, relation, and quality flags. Verify missing conditions and distinguish assay taxonomy from target taxonomy.
- [x] [minor] Round-trip raw source records and typed values through a versioned file archive in both native precisions.
- [x] [minor] Verify mismatch, unsupported interpretation, invalid scalar, schema, and write-error paths.
- [x] [minor] Measure import, cached projection, and archive writing while retaining the default `no_std` core.
- [x] [minor] Verify hosted CI and crate packaging on 0.4.0 merge revision `d6d788bcfe3ed6c5240237be3fe8ad292c7e1aa0`.

## Completed work and later gates

- [x] [patch] Qualify the bootstrap, Aequitas, Eunomia and chemical identity contracts through v0.1.3.
- [x] [patch] Qualify v0.1.4 target identity syntax and taxonomy separation through hosted CI.
- [x] [minor] Implement structured assay evidence and document the pre-1.0 migration in ADR 0005 and the changelog.
- [x] [minor] Verify assay value domains, two native precisions, and the public affinity entry point.
- [x] [minor] Integrate the analytical PK reference and verify its 14-test workspace and runnable example.
- [x] [minor] Preserve affinity concentration uncertainty and limit qualifiers.
- [x] [minor] Verify inline and borrowed assay storage, parser equivalence, and validation in native precision.
- [x] [minor] Resolve the Aequitas registry dependency and verify the packaged core with an independent consumer.
- [ ] [minor] Verify identities and crosswalks against registries, including variants, binding sites, and complex stoichiometry.
- [ ] [minor] Acquire independently verified PK and assay-specific affinity data.
- [ ] [minor] Qualify the exploratory model against mass-balance and independent evidence criteria before calibration.
- [x] [arch] Register Panacea under [Atlas ADR 0074](https://github.com/ryancinsight/atlas/blob/cb79024466dcf49632e3585da43f3d336850bfa9/docs/adr/0074-panacea-pharmacology-promotion.md) and [Atlas #903](https://github.com/ryancinsight/atlas/pull/903). The [reference analysis](https://github.com/ryancinsight/atlas/actions/runs/47995541612) passes on the registered 0.6.0-alpha.2 pin; registration is distinct from V1 qualification.
- [x] [minor] Publish a qualified registry release and verify resolution from crates.io.
