# Changelog

## 0.7.0-alpha.19

### Breaking

- [minor] Type pharmacokinetic absorption and elimination constants as
  Aequitas `FirstOrderRateConstant` (s⁻¹). A frequency, including hertz,
  and a nuclear `DecayConstant` no longer type-check.
  `OneCompartment::new` and `MetaboliteAccounting::new` take that
  quantity. `OralExposure::new` takes `OralRates { absorption, elimination }`
  so `k_a` and `k_e` are written by field name. Build `k` from a half-life
  with `FirstOrderRateConstant::from_half_life`, and read min⁻¹ and h⁻¹
  with `PerMinute` and `PerHour`. The base-SI value each solver uses is
  unchanged.
  [Issue 63](https://github.com/ryancinsight/panacea/issues/63),
  [aequitas#259](https://github.com/ryancinsight/aequitas/issues/259).
  `ryancinsight/atlas` `verification/panacea-reference` still passes
  `Frequency` to `OneCompartment::new` and needs this version.

## 0.7.0-alpha.18

### Changed

- [patch] Share the [Bliss panel fold](https://github.com/ryancinsight/panacea/issues/54)
  across both crates. Skip neutral effects after validation, use constant
  scratch space and verify panels, courses and corners against exact references.
- [patch] Take prometheus-kinetics 0.1.0 from crates.io in the compartment-pk
  verification crate instead of its git revision. The released crate carries
  the same code.

## 0.7.0-alpha.17

### Breaking

- [minor] Require Eunomia 0.13, Aequitas 0.11, Horae 0.6 and Asclepius
  0.6. Their scalar bounds and quantity, instant and response types appear
  in the public API, so callers must resolve the same versions. Bliss
  panels in panacea-core now use the Asclepius 0.6 composition that
  panacea-response already used.
- [minor] Use the published Asclepius 0.6 Hill law over molar
  concentration with a validated `HillSlope`. Its separate `HillError` is
  gone, so Panacea reports one Asclepius error family:
  `DirectError<'source, T>::Law` carries `InvalidValue<T>`;
  `DirectCellKill::predict`, `IntervalError<T>::{Lower, Upper}` and
  `SampleFailure::Response` carry `ResponseError<T>`. A rejected
  concentration is `InvalidValue` of kind `HillObservation` with the
  rejected scalar, and a lost positive effect is
  `UnresolvedPositive { kind: Probability }`. `DirectError` and
  `IntervalError` are now generic over the scalar and implement
  `PartialEq` but no longer `Eq`.

### Changed

- [patch] Require Eunomia 0.13.1 as the floor. From 0.12.2 through 0.13.0
  Eunomia evaluated complex float products up to 19 times slower; 0.13.1
  restores them.
- [patch] Resolve Asclepius 0.6.0 and Horae 0.6.0 from crates.io and
  regenerate the lockfile; the Asclepius Git revision is gone.
- [patch] Pass the fit's own concentration and Hill slope to the direct
  Asclepius law. The Aequitas 0.5/0.6 unit bridge and its second Aequitas
  dependency are removed.
- [patch] Registry Bliss panels keep the union of two least positive
  subnormal effects instead of reporting `UnresolvedPositiveResponse`.
  Single-precision ChEMBL nanomolar values are correctly rounded once:
  18 100 nM gives `0.0181_f32` mol/m³, one ulp above the 0.12 result.
- [patch] Track prometheus-kinetics at its eunomia 0.13 merge commit with a
  caret requirement; the `=0.1.0` pin on the old revision is gone, so the
  workspace resolves one Eunomia.

## 0.7.0-alpha.16

### Breaking

- [minor] On the unreleased 0.7 line, replace `ExposureCourse::times`
  with `offsets` and supply the model input `origin` as a Horae instant.
  Alternatively use `SamplingClock::course`. Matched scenarios now reject
  unequal input instants even when all elapsed offsets coincide.
- [minor] Construct the turnover estimate and each uncertainty with
  `enzyme::TurnoverRate::from_base(events_per_second)` on the reported
  enzyme basis. Sampling frequencies no longer type-check here.

## 0.7.0-alpha.15

### Added

- [minor] Add `SamplingClock` and `ClockError` for checked Horae sampling
  points with caller-owned offsets under `pharmacodynamics`.

### Fixed

- [patch] Preserve the exact effect in fully validated panels with one
  positive observation, including subnormals. Multiple positive effects
  still depend on the registry provider's survival product.

### Changed

- [patch] Fold complete synchronous decline paths over validated slices.
  Use a fused predecessor for inexact outward differences. Preserve
  original indices and the cooperative sample budget.

## 0.7.0-alpha.14

### Added

- [minor] Opt into `panacea-response/stages` for ordered Moirai inline,
  scoped parallel, local async and scheduled parallel async decline
  queries with explicit capacity. Async stages budget each path separately.

### Changed

- [patch] Share the numerical projection and decline prefix across policies.
  Preserve allocation-free direct and cooperative queries and the registry
  dependency boundary of panacea-core.

## 0.7.0-alpha.13

### Added

- [minor] Expose a cooperative scenario view for maximum decline with a
  nonzero sample budget and self-waking yields. Preserve error order,
  original witnesses and both independent response bounds.

### Changed

- [patch] Share the direct and cooperative transitions through moirai-stream.
  Reduce prefix storage and compute lattice constants from native format
  limits. Keep the provider dependency confined to panacea-response.

## 0.7.0-alpha.12

### Added

- [minor] Compute the maximum nonnegative decline on a named trajectory
  or across matched scenarios. Return the native witness, elapsed offsets
  and outward bounds on the maximum. Reject invalid windows and retain
  the first unresolved in-window sample with its scenario and agent.

## 0.7.0-alpha.11

### Added

- [minor] Bound signed changes between scheduled offsets on each named
  trajectory and across matched trajectories with witness IDs.
- [minor] Propagate explicit two-offset concentration boxes through
  fixed fits and compute a conditional simultaneous coverage floor.
- [minor] Validate observed panels independently of composition and
  expose the fused Asclepius strategy through panacea-response.

### Changed

- [patch] Centralize typed Aequitas transfers with compile-time scale
  checks. Use the provider catalytic activity concentration dimension
  for molar concentration rate and update Eunomia to 0.12.2.

## 0.7.0-alpha.10

### Added

- [minor] Qualify named joint tracer alternatives on matched elapsed
  offsets with source-aware identity checks across courses.
- [minor] Stream complete scenario trajectories and pointwise
  concentration and response ranges. Retain the IDs attaining each
  native extremum, outward response bounds and indexed failures.

## 0.7.0-alpha.9

### Added

- [minor] Bind one-compartment tracer evidence to a strictly increasing
  elapsed-time schedule. Expose the initial amount to distinguish an
  untreated control from loss of concentration resolution.
- [minor] Stream fixed-fit direct and independent combination responses
  in panacea-response, retaining assay provenance and indexed failures.

## 0.7.0-alpha.8

### Added

- [minor] Describe matched marginal exposure evidence with an explicit
  Cartesian domain or a union of feasible concentration boxes.
- [minor] Propagate the joint domain through fixed direct fits and the
  Asclepius independent combination response. Retain native corner
  extrema, outward bounds, region indices and the original records.

## 0.7.0-alpha.7

### Added

- [minor] Qualify explicit reported and confidence intervals for a
  named agent under the core pharmacodynamics feature.
- [minor] Propagate exposure through a fixed direct response fit in
  panacea-response. Return native endpoint predictions and an outward
  numerical enclosure with endpoint-specific failure diagnostics.

## 0.7.0-alpha.6

### Added

- [minor] Qualify zero-baseline cell-kill fits under pharmacodynamics in
  panacea-core. Share assay and agent validation with Bliss panels.
- [minor] Add the workspace-only panacea-response adapter for borrowed
  direct Hill predictions via Asclepius. Verify the resulting monotherapy
  and combination predictions against synergy 1.0.0.

## 0.7.0-alpha.5

### Added

- Couple matched pharmacodynamic cell-kill evidence to the Asclepius
  Bliss independence law under the optional pharmacodynamics feature.
- Qualify two-agent and three-agent expectations with published model
  examples, the independent synergy package and exact joint-event counts.

## 0.7.0-alpha.4

### Added

- Evaluate single-substrate Michaelis–Menten initial rates from a
  source-linked point K_m, enzyme-normalized k_cat and typed concentrations.
- Qualify the dimensional rate against published human DPP4 turnover data.

### Changed

- Share scaled saturation across initial enzyme turnover, transporter uptake
  and brain efflux.

## 0.7.0-alpha.3

### Added

- Evaluate one-site initial substrate uptake from point K_m evidence and
  a typed, specimen-normalized capacity. Preserve the original assay,
  capacity uncertainty and parameter provenance.
- Qualify the rate law with published human GLUT1 fit parameters.

### Changed

- Share scaled one-site flux arithmetic and the molar amount-rate
  quantity with the compartment PK brain-efflux model.

## 0.7.0-alpha.2

### Added

- Evaluate reversible competitive enzyme inhibition from matched
  point K_i and substrate K_m evidence and typed free concentrations.
- Retain small remaining and inhibited activity fractions and verify
  the mapping against published human DPP4 kinetics.

### Changed

- Share native scaled arithmetic between inhibition and brain exposure.

## 0.7.0-alpha.1

### Added

- Evaluate single-site equilibrium occupancy from a validated point K_d
  and typed free ligand concentration, retaining the source affinity.
- Qualify the endpoint admission, native precision and range behavior
  with a measured acetazolamide K_d and independent analytical cases.

## 0.6.2

### Changed

- Qualify the analytical compartment model against two independent MoBi
  trajectories for remaining tracer, formed product and concentration.
- Record the pinned OSPSuite capture and verify the quantity mappings
  and conservative ledger in both native precisions.
- Resolve the ChEMBL feature with Serde 1.0.230 after the 1.0.229 yank.

## 0.6.1

### Changed

- Qualify exact exposure increments across restarts with nonzero cumulative
  histories, including fully bound pools with both barrier routes enabled.
- Verify fixed-yield routing, retention without metabolite clearance and
  loss-to-exposure identities in both native precisions.

## 0.6.0

### Added

- Qualify first-order oral absorption, unbound plasma and brain exposure,
  and passive transfer with competitive barrier efflux.
- Account for formation and clearance of one circulating primary
  metabolite and its unbound exposure.

### Changed

- Verify the supported models against independent continuous and discrete
  trajectories, two native precisions, and three integration grids.
- Verify package compatibility and replay the barrier comparison in a
  standalone source-archive consumer.

## 0.6.0-rc.1

### Changed

- Freeze the qualified oral, brain and metabolite models and their reference
  fixtures for package and downstream verification.

## 0.6.0-beta.1

### Changed

- Qualify coupled parent and metabolite accounting and both directions of
  barrier transfer against independent trajectories.
- Replay the documented fixtures and require conservation, nonnegative
  states, typed exposure, and binary64 grid refinement.

## 0.6.0-alpha.3

### Added

- Extend the parent exposure model with one circulating primary metabolite,
  typed unbound concentration and exposure, and cumulative loss accounting.
- Check the joint tracer balance and parent/metabolite trajectories through
  the Horae stepper in both native precisions.

## 0.6.0-alpha.2

### Added

- Add typed unbound brain concentration and exposure by coupling the oral
  tracer to a reversible passive barrier and a competitive efflux site.
- Verify amount balance, analytic exposure, concentration boundaries, and
  recoverable barrier flux in both native precisions.

## 0.6.0-alpha.1

### Added

- Add an allocation-free Horae system for first-order depot absorption and
  elimination, with typed unbound plasma concentration and cumulative exposure.
- Qualify the oral tracer at zero, equal, and unequal elimination rates against
  independently computed analytical and discrete trajectories.

## 0.5.2

### Changed

- Qualify fourth-order RK4 convergence and backward Euler stiff-step error
  against a reversible, two-volume transport reference in both native precisions.
- Verify the stiff predictor rejection boundary and document the residual,
  truncation and roundoff bounds for the tested steps.

### Fixed

- Require `serde_json` 1.0.157 or later for the optional ChEMBL feature,
  covering RustSec advisories RUSTSEC-2026-0649 and RUSTSEC-2026-0650.

## 0.5.1

### Changed

- Qualify per-species, volume-weighted conservation and external solute
  loss against independent integer amount balances in both native precisions.
- Verify nonnegative transport at empty compartments, the smallest positive
  clearance, and the forward Euler step limit with the Horae stepper.

## 0.5.0

### Added

- Optional `compartment-pk` feature for typed, fixed-volume solute
  transfer and external clearance. A generic Horae system evaluates
  local reactions over borrowed concentration blocks.
- A separate verification consumer couples the real Prometheus network to
  the Panacea model and advances it with Horae in both native precisions.

### Changed

- Share native binary normalization with the analytical PK solver.
  Optional receiving-compartment indices occupy one machine word.
- Derive the state dimension from the borrowed topology. Reuse a block
  validator for concentrations and derivatives, preserving first-error
  attribution. Carry each receiving index with its computed gain.

## 0.4.4

### Changed

- Decode a qualified target component in the parent record's pass. Retain
  source attribution, diagnostic precedence, and component-relative locations
  when decoding fails.
- Cache ChEMBL observations as one native concentration and its qualifier.
  Expand to the general affinity contract when callers request the projection.
- Share the attributed fixture between import, replay, and benchmark targets.

## 0.4.3

### Fixed

- Recover the native rounding residual of finite rate-time products when
  it can materially affect normal one-compartment decay.

### Changed

- Evaluate one transcendental per ordinary result by computing the smaller
  complementary fraction directly. Reuse the same product residual in
  the scaled path and enable libm's hardware selection through the existing
  Eunomia scalar operation. The model and state layouts stay allocation-free.

## 0.4.2

### Fixed

- The ChEMBL example accepts an output path and stages the archive there
  before atomically replacing the previous snapshot. Repeating the same
  import overwrites one archive with identical bytes. The example still
  accepts four arguments for streaming to stdout.
- Verify version-1 serialization across native precisions, including
  unchanged provider payloads and explicit rejection of future revisions.

## 0.4.1

### Fixed

- Reject positional JSON records and archive envelopes. Duplicate projected
  members and malformed fields report the corresponding ChEMBL record.
- Require explicit reporting of interval, text and variant fields before
  qualifying an observation. Recapture complete source records if a snapshot
  contains only selected API fields.

## 0.4.0

### Added

- Optional `chembl` feature for qualified literature binding observations with
  direct single-protein assignments. Import a ChEMBL release status, activity,
  assay, and target and project their standardized concentration into the
  existing affinity contract.
- Versioned JSON snapshots retain the four source records, including original
  values, duplicate flags, and metadata outside the typed projection.
  Snapshot reload revalidates the source joins and scalar value.
- A streaming file example and a ChEMBL 37 integration fixture. The default
  core retains its `no_std` dependency graph.

### Changed

- Resolve whether an assay description contains text during ingestion, so
  repeated affinity projections do no source-text scanning.

## 0.3.2

### Fixed

- Preserve elimination across subnormal rate-time products. Round the exact
  dyadic product from below to account for the strict exponential correction
  at a midpoint. Apply the same midpoint rule to subnormal concentration at
  positive time in this regime.
- Preserve late-time concentration when decay or remaining amount passes
  through the subnormal range. Scale amount and volume before division and
  verify 70 independent cases per native precision.

### Changed

- Keep zero-rate and zero-time evaluation on a compact path. Consolidate the
  ordinary and underflow evaluation paths into native-scalar implementations
  and qualify them against independent fixtures in both precisions.

## 0.3.1

### Changed

- Compact the private protein identity layout and check isoform separators at
  their two legal offsets. Keep borrowed accessors, equality, hashing, and
  debugging behavior.
- Validate fixed InChIKey blocks and recognize leading ASCII assay text before
  falling back to Unicode validation. Preserve identifier acceptance and
  assay error order.
- Reuse a fixed corpus for compatibility tests and throughput measurements.
  Document native-precision record sizes and the cost of reading a previously
  parsed accession in the gap audit.

## 0.3.0

### Breaking

- `Affinity::concentration` now takes a `ConcentrationEstimate<T>`. Wrap a
  legacy point value with `ConcentrationEstimate::point(old_value)`.
  A reported limit retains its inequality and cannot serve as a point estimate.
- Source Aequitas 0.5.0 from crates.io. Downstream code that used the previous
  Git-derived quantity type should resolve the registry crate alongside Panacea.

### Added

- Preserve concentration limits, standard deviation, standard error, reported
  intervals, and confidence intervals. `Affinity::validate` reports which
  concentration, provenance, or assay check failed.
- Share assay context by reference across multiple records through the same
  statically dispatched affinity API. The default form still stores the assay
  inline.

### Changed

- Reuse canonical decimal parsing and stop Unicode provenance checks after the
  first non-whitespace character. Share scalar domain checks with assay and PK
  validation.
- Verify the actual crate archive in hosted CI.

## 0.2.0

### Breaking

- Replace `Affinity::assay: &str` with `AssayContext<'_, T>`. To migrate an
  existing description, set `method: None`, `protocol: Some(description)`,
  and `conditions: AssayConditions::default()`. Populate structured fields
  from reported evidence and use `AssayContext::validate` for field-specific
  errors. `Affinity::is_valid` now includes assay validation.

### Added

- Record conditions with typed quantities, finite pH, identified substrate
  and inhibitor lists, expression host, reported protein conformation,
  inhibition mode, binding site, and measurement notes.
- Include the analytical one-compartment PK reference and its typed tracer example.
