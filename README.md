# Panacea
Computational pharmacology and therapeutic discovery for Atlas. Research use only; no clinical dosing or efficacy claims.

The initial workspace separates assay evidence from predicted or assumed parameters. See [roadmap](docs/ROADMAP.md) and [engineering contract](AGENTS.md).
Run `cargo test --locked --workspace`. The original dimensionless Parkinson feedback model is an exploratory reference, not calibrated PBPK/QSP. Batch replay and model qualification remain backlog items.

Chemical identity uses registry-scoped PubChem CIDs, ChEMBL accessions and full InChIKeys. Syntax validation is not registry verification or molecular equivalence. Registry crosswalks require cited source evidence.

Molecular targets use UniProtKB accession/isoform and NCBI taxonomy identities or Complex Portal identifiers. Gene IDs are distinct and cannot substitute for protein targets. Syntax checks do not establish registry membership or correct organism mapping.

Affinity records carry [structured assay context](docs/adr/0005-structured-assay-context.md):
reported methods and protocols, Aequitas quantities, native-precision pH,
identified reagents and molecular context. Assay conditions preserve missing
values. See the [changelog](CHANGELOG.md) for the 0.2.0 assay-field migration.

The [analytical PK reference](docs/analytical-pk-reference.md) includes a runnable
abstract tracer example with closed-form mass balance. Elimination and
absorption constants are Aequitas `FirstOrderRateConstant` values. The native
scalar solver evaluates complementary decay fractions with one transcendental on
the ordinary path.


Affinity concentrations preserve [reported uncertainty and limits](docs/adr/0006-qualified-affinity-evidence.md).
Records with a shared assay can borrow one context. Records with a unique assay
can keep it inline. The [changelog](CHANGELOG.md#030) describes the field and
provider-source migration. Reproduce the validation microbenchmarks with
`cargo bench --locked -p panacea-core --bench validation`.


The optional `compartment-pk` feature adds
[fixed-volume compartment balances](docs/adr/0008-compartment-balances.md)
with typed clearance and the Horae stepping interface. The coupled tracer
test uses [`prometheus-kinetics` from crates.io](docs/adr/0008-compartment-balances.md#verification-and-distribution)
only in the verification crate. Run it with
`cargo test --locked -p panacea-compartment-verification`. Measure the
transport path with
`cargo bench --locked -p panacea-core --features compartment-pk --bench compartment_pk`.

The [integration reference](docs/compartment-integration-reference.md) qualifies
RK4 convergence and backward Euler stiff-step error on a reversible transport
pair in both native precisions.

Under the same feature, the [oral exposure reference](docs/oral-exposure-reference.md)
models first-order depot absorption and elimination, with unbound plasma
concentration and its time integral. Verify the reference trajectories with
`cargo test --locked -p panacea-core --features compartment-pk --test oral_exposure`.

The [brain exposure reference](docs/brain-exposure-reference.md) extends the
oral tracer with reversible passive transfer and competitive efflux. It
reports unbound brain concentration and its time integral. Run the
ledger, competition, and trajectory checks with
`cargo test --locked -p panacea-core --features compartment-pk --test brain_exposure`.

The [metabolite accounting reference](docs/metabolite-accounting-reference.md)
tracks one circulating primary metabolite formed from parent removal. It
reports unconverted parent loss, metabolite elimination and unbound
metabolite exposure. Verify the joint tracer ledger with
`cargo test --locked -p panacea-core --features compartment-pk --test metabolite_accounting`.

The [independent PBPK comparison](docs/pbpk-qualification.md) verifies
the coupled and competitive barrier cases in both native precisions and
checks RK4 refinement over three grids. The
[exposure and balance limits](docs/metabolite-accounting-reference.md#exposure-and-balance-limits)
check exact amounts and concentration-time integrals with nonzero histories
and restarted Horae steps. The [MoBi reference comparison](docs/mobi-reference.md)
replays the independently exported first-order reaction at two volumes
and checks the analytical compartment API and its unit mappings.

[Single-site equilibrium target engagement](docs/equilibrium-binding.md)
uses point dissociation evidence and a typed free ligand concentration
to compute an occupied fraction. The model borrows the source affinity
and its assay. Run the measured-reference replay with
`cargo test --locked -p panacea-core --test equilibrium_binding`.

[Competitive enzyme inhibition](docs/competitive-inhibition.md) pairs
point K_i and K_m evidence and evaluates the remaining and inhibited
initial-rate fractions from typed free concentrations. The reference
replays published human DPP4 parameters.

[Single-site transporter uptake](docs/saturable-uptake.md) evaluates initial
substrate flux from a point K_m and a typed capacity with its specimen basis.
The reference replays published human GLUT1 fit parameters. Run
`cargo test --locked -p panacea-core --all-features --test transporter_kinetics`
to verify the reference and the shared brain-efflux route.

[Enzyme initial-rate kinetics](docs/enzyme-initial-rate.md) evaluates a
single-substrate Michaelis–Menten rate using K_m, a turnover number and
typed substrate and enzyme concentrations. The published reference
replays human DPP4 turnover under the reported assay conditions.

The optional pharmacodynamics feature couples matched monotherapy effects
to Asclepius for an [independent cell-kill reference](docs/bliss-response.md).
The panel retains reported exposures, assay context and evidence status.

The same feature qualifies EC50, slope and maximum-effect evidence in
CellKillFit. The [direct concentration response](docs/direct-response.md)
uses DirectCellKill in the separate panacea-response workspace crate.
The [workspace lockfile](Cargo.lock) resolves Asclepius 0.9.0 from
crates.io for both crates. See [response dependencies](docs/direct-response.md#response-dependencies)
for the locked versions and the [registry consumer check](gap_audit.md#070-alpha22--registry-resolution)
before resolving a new application lockfile.
Run the independent two-curve and combination replay with
`cargo test --locked -p panacea-response --test direct`.

For [bounded exposure uncertainty](docs/bounded-exposure.md), pass a
CellKillExposure with explicit concentration limits to
`DirectCellKill::predict_interval`. The workspace adapter returns both
native endpoint predictions and an outward numerical enclosure at fixed
fit parameters. Run `cargo test --locked -p panacea-response --test bounded`.

For [matched exposures](docs/joint-exposure.md), pass the ordered direct
models and a JointExposure to `BlissInterval::predict`. Choose the full
Cartesian product or specify feasible regions. Only feasible corners
contribute to the bounds. No joint confidence level is inferred.
Run `cargo test --locked -p panacea-response --test joint`.

For [time-indexed response](docs/response-course.md), pass ordered direct
models and an ExposureCourse to `ResponseCourse::new`. To sample on a
Horae clock, call `SamplingClock::new(origin, &points, &mut offsets)` once
and pass `clock.course(&tracers)` to each response view. Matched courses
compare the input instant and elapsed offsets. Enzyme estimates and
uncertainties use `enzyme::TurnoverRate` on the stated enzyme basis. Iterate over
`course.samples()` for each tracer concentration, its direct prediction
and the same-time independent response. Each time represents a separate
assay on the fixed protocol. Run
`cargo test --locked -p panacea-response --test course`.

For [matched uncertainty over time](docs/matched-scenarios.md), bind
a slice of named ExposureScenario records with `ResponseScenarios::new`.
Use `trajectories()` for changes within the same scenario. Use
`envelopes()` for ranges at each time. The scenario supplying an extreme
can change when paths cross. Run
`cargo test --locked -p panacea-response --test scenarios`.

For [paired changes](docs/paired-change.md), call
`set.paired_change(from, to)` with schedule indices. The result gives
destination minus origin and identifies the scenarios attaining both
native extremes. Use `IntervalChange::predict` only when all combinations
of the two concentration boxes are admissible. For observed panels,
`panel.expected_kill()` and `panacea_response::expected_kill(&panel)`
share one allocation-free fold. Courses and interval corners use the
same fused pairs for the same ordered effects. Run
`cargo test --locked -p panacea-response --test panel --test course` for
[small-effect parity](docs/bliss-response.md#independent-verification).

For the [maximum response decline](docs/window-decline.md), call
`set.maximum_decline(first, last)` with inclusive schedule indices.
The result gives the largest nonnegative drop within a single scenario,
its ID and sample pair, and bounds on the maximum across all scenarios.
Call the same method on one trajectory to restrict the comparison.
For cooperative evaluation, await
`set.cooperative(budget).maximum_decline(first, last)` with a
`NonZeroUsize` sample budget. Both paths use the [Moirai fold](docs/adr/0009-incremental-response-reduction.md).
The default response graph needs no executor. The optional `stages` feature
on the source-only response crate adds [ordered Moirai policies](docs/window-decline.md#ordered-scenario-stages)
for inline, scoped parallel, local async and scheduled parallel async work.
Use the portable query for short windows. The [measurements](docs/response-audit.md)
show when worker costs dominate.

The optional `chembl` feature imports qualified ChEMBL literature binding
observations and writes [versioned evidence snapshots](docs/adr/0007-chembl-evidence-snapshots.md).
Pass the destination after the four captured source objects:

```sh
cargo run --locked -p panacea-core --features chembl --example chembl_snapshot -- \
  status.json activity.json assay.json target.json snapshot.json
```

The example validates the inputs, writes a temporary file in the destination
directory, and replaces the snapshot after the write succeeds. Replaying the
same capture at the same path yields the same complete archive. Omit the
destination to stream to standard output.

The [attributed ChEMBL 37 fixture](crates/panacea-core/tests/fixtures/chembl37/README.md)
contains a complete input set. API users can reload the snapshot from a string
and obtain a typed affinity view in the requested scalar precision.
Capture complete source objects so the importer can verify the interval,
text and variant fields. Both import and reload report the source record
when a projected member is missing, duplicated or malformed.
