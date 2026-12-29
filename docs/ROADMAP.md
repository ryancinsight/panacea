# Incremental roadmap

The [checklist](../CHECKLIST.md) tracks **0.7.0-alpha.23**. The
[PBPK comparison](pbpk-qualification.md) qualifies the supported research
models with independent trajectories. The **0.6.1** patch verifies
[exposure and mass-balance limits](metabolite-accounting-reference.md#exposure-and-balance-limits).
The **0.6.2** patch verifies [two MoBi transfer cases](mobi-reference.md).
The first pharmacodynamics increment qualifies
[single-site equilibrium target engagement](equilibrium-binding.md).
The second increment qualifies [competitive enzyme inhibition](competitive-inhibition.md).
The third increment qualifies [saturable transporter uptake](saturable-uptake.md).
The fourth increment qualifies [enzyme initial rates](enzyme-initial-rate.md)
against published substrate turnover parameters. The fifth increment
qualifies [cell-kill response coupling through Asclepius](bliss-response.md).
The sixth increment qualifies [direct concentration response](direct-response.md)
through Asclepius. The seventh increment qualifies [bounded exposure
uncertainty](bounded-exposure.md) at fixed response parameters.
The eighth increment qualifies [matched exposure intervals](joint-exposure.md)
through the independent combination model on explicit feasible regions.
The ninth increment qualifies [time-indexed response](response-course.md)
against the MoBi exposure capture and exact joint outcome counts.
The tenth increment qualifies [matched exposure scenarios](matched-scenarios.md)
across time with separate path and pointwise views.
The eleventh increment qualifies [paired changes](paired-change.md)
on named paths or a declared product of continuous intervals.
The twelfth increment bounds [maximum decline](window-decline.md)
over all ordered pairs within a schedule window and each named path.
The thirteenth increment shares one [Moirai reduction](adr/0009-incremental-response-reduction.md)
across direct and cooperative evaluations with a per-poll sample budget.
The fourteenth increment qualifies [ordered Moirai stages](adr/0010-ordered-scenario-stages.md)
for independent scenarios, including parallel futures.
The fifteenth increment adds [typed sampling clocks](response-course.md),
preserves single positive panel effects and reduces the synchronous
[decline scan cost](response-audit.md).
The sixteenth increment verifies [input and turnover identity](adr/0011-course-and-turnover-identity.md).
The seventeenth increment unifies the registry provider graph. The
eighteenth qualifies [fused panel parity](bliss-response.md) for
[issue 54](https://github.com/ryancinsight/panacea/issues/54).
Alpha.20 updates the [response dependencies](direct-response.md#response-dependencies)
to Asclepius 0.9.0. Alpha.21 bounds [consecutive qualifying readouts](threshold-run.md)
within each scenario, without interpolation. Alpha.22 raises the Eunomia
requirement to 0.13.18. Alpha.23 [aligns the providers](https://github.com/ryancinsight/panacea/issues/79)
on Eunomia 0.14.1 and [restores fresh registry resolution](../gap_audit.md#070-alpha23--registry-resolution).

- [patch] After each provider release affecting Panacea, repeat the
  [consumer check](../verification/registry_consumer.py) against the
  published core without adjusting the consumer lockfile.

The [gap audit](../gap_audit.md) records verification and provider readiness.
The [changelog](../CHANGELOG.md) records completed code changes.

## Version and release rules

- A patch corrects or qualifies behavior within its minor line's existing
  public contract. Compatible performance, memory, documentation, and
  verification work can ship as patches. A new public capability or a changed
  public contract takes a new minor version before 1.0. Record breaking changes
  and the migration in the changelog. Apply standard SemVer after 1.0.
- Each patch below is a scoped development candidate. Confirm its need and its
  exit evidence against the preceding revision before committing to release.
  Use published tags and registry receipts as release evidence. A version
  merged into `main` is a source milestone.
- Verify the exact candidate using the [engineering contract](../AGENTS.md),
  applicable CI, and downstream compatibility checks. Establish numerical
  tolerances from analytical or independent reference evidence before testing
  a fix. Apply the patch-sized gates below in addition to those standing checks.
- Reassess later patch numbers when a candidate is withdrawn or reclassified.
  Keep qualified work on its current line. Maintain an older line when a
  downstream compatibility need warrants a backport.

## Landed source lines

| Line | Landed scope | Patch sequence and gate |
| --- | --- | --- |
| 0.1.0–0.1.4 | Initial evidence contract, Aequitas, Eunomia, compound identity, and molecular target identity | Historical baseline. Open a compatible maintenance patch only for a confirmed consumer regression in this line. Verify the consumer against the exact historical dependency graph. |
| [0.2.0](adr/0005-structured-assay-context.md) | Structured assay conditions and the analytical one-compartment PK reference | **0.2.1, conditional:** backport a parser or evidence-validation correction needed by a 0.2 consumer. Reproduce the defect on 0.2.0, then verify the fix with the existing assay and provider types and the affected consumer. |
| [0.3.0](adr/0006-qualified-affinity-evidence.md) | Qualified affinity concentrations, shared assay storage, and registry-compatible packaging | **0.3.1:** qualified validation throughput and shared-assay memory. **0.3.2:** qualified rate-time underflow and the analytical PK reference boundaries. **0.3.3, conditional:** correct a real compatibility or packaging regression found by downstream qualification. |

### 0.3.x patch gates

- **0.3.1 [patch]** The [gap audit](../gap_audit.md#031-validation-qualification) records the measurements. Preserve identifier acceptance, validation results, and
  first-error ordering across representative and adverse inputs. Reproduce
  throughput using the same workloads and build settings on the baseline and
  candidate. Record the hardware, toolchain, timings and sample spread.
  Verify inline and shared layouts in both scalar precisions and account for
  the shared context once per group. Report any speed or memory trade-off on
  its measured workload.
- **0.3.2 [patch]** Use the closed-form one-compartment solution and independent
  higher-precision or analytically derived fixtures to check remaining amount,
  eliminated amount, concentration, and mass conservation. Include signed
  zero, adjacent representable values, underflow, overflow, and finite extremes
  in both native precisions. Explain the expected rounding or failure outcome
  for each boundary. Keep the existing model and public quantity types.
- **0.3.3 [patch], conditional** Reproduce a package or consumer regression on
  a source revision or published artifact. Verify the fix against the exact
  candidate and a fresh consumer without local overrides. For an authorized
  publication, verify registry resolution again against the published archive.

## Planned pre-1.0 lines

The numbering below assigns new public capabilities to minor milestones.
Evidence ingestion and compartment PK each get a minor line before PBPK.
The later capability sequence follows those prerequisites. External datasets
and reference-tool comparisons enter a qualification gate once the inputs,
versions, permissions, and acceptance criteria are recorded.

| Line | Scope of the `.0` milestone and its exit gate | Planned compatible patch work and individual exits |
| --- | --- | --- |
| **0.4.x** | **0.4.0 [minor] · Evidence ingestion.** [Ingest qualified ChEMBL literature binding observations](adr/0007-chembl-evidence-snapshots.md) through a versioned evidence format. Preserve source attribution, registry identity, units, qualifiers, uncertainty, and missing fields. Verify source-to-record-to-persistence round trips on real, cited fixtures. | **0.4.1 [patch] · Import validation.** Use source fixtures to verify rejection and attribution for malformed, duplicate, ambiguous, and incomplete records. **0.4.2 [patch] · Format compatibility.** Verify lossless round trips for supported schema revisions and replay interrupted or repeated imports without duplicating accepted evidence. **0.4.3 [patch] · Normal PK decay precision.** Compare native rate-time residuals with the independent Decimal corpus and qualify the complementary evaluation against the same benchmark inputs. |
| **0.5.x** | **0.5.0 [minor] · Compartment PK.** [Evaluate typed fixed-volume compartment balances](adr/0008-compartment-balances.md) through Horae and verify stoichiometric coupling with the [Prometheus verification consumer](adr/0008-compartment-balances.md#verification-and-distribution). Keep the verification dependency outside the core registry graph. Use the analytical tracer before qualifying stiff integration. | **0.5.1 [patch] · Conservation and positivity.** Qualifies closed and open systems against the integer amount ledger, the zero-clearance boundary, and Horae's forward Euler positivity limit. **0.5.2 [patch] · Integration qualification.** Verify RK4 convergence and backward Euler stiff-step error against the [two-volume transport reference](compartment-integration-reference.md), including the negative-predictor boundary. |
| **0.6.x** | **0.6.0 [minor] · PBPK and exposure.** Qualify absorption, elimination, free plasma and brain exposure, barrier competition, and metabolite accounting within the supported model. Use independently documented PK reference cases before expanding coverage. | **0.6.1 [patch] · Exposure and balance.** Qualify exact closed, fully bound and clearance limits with nonzero loss and exposure histories in both native precisions. **0.6.2 [patch] · Reference interoperability.** Replay the [two pinned MoBi reaction paths](mobi-reference.md) with explicit tracer and unit mappings and quantified residuals. |
| **0.7.x** | **0.7.0 [minor] · Target engagement and pharmacodynamics.** Qualify binding, inhibition, transport, and enzyme kinetics against measured evidence. Establish supported links to response, feedback, interactions, and exposure uncertainty through the applicable providers. | **0.7.1 [patch] · Kinetic boundaries.** Verify analytical limits, dimensional consistency, and distinct handling of binding and response endpoints. **0.7.2 [patch] · Response reproducibility.** Replay supported time courses and uncertainty cases against reference values. Verify that invalid conditions produce explicit diagnostics. |
| **0.8.x** | **0.8.0 [minor] · Parkinson QSP.** Qualify the planned transporter, enzyme, vesicle, protein-modification, synuclein, mitochondrial, and lysosomal modules individually before coupling. Establish a coupled reference case with explicit boundaries between initiation, progression, symptoms, and irreversible loss. | **0.8.1 [patch] · Component and coupling checks.** Verify dimensional closure, component conservation laws, and the supported solver convergence properties. **0.8.2 [patch] · Calibration replay.** Reproduce stated calibration and held-out results with recorded initialization, seeds, provider revisions, and uncertainty. Preserve the interpretation limits of exploratory models. |
| **0.9.x** | **0.9.0 [minor] · Inference and identifiability.** Add supported identifiability diagnostics, Bayesian inference, and comparison of causal hypotheses with explicit holdout design. Demonstrate parameter recovery on an independent reference before interpreting real data. | **0.9.1 [patch] · Inference calibration.** Check parameter recovery and interval coverage against predeclared criteria and seeded reference cases. **0.9.2 [patch] · Holdout reproducibility.** Replay supported fits with pinned inputs and seeds, and verify that calibration and holdout membership remain disjoint. |
| **0.10.x** | **0.10.0 [minor] · Molecular structure and docking.** Qualify adapters and affinity benchmarks for supported repurposing and molecular-design research workflows. Record the role and limitations of each reference tool, including RDKit, Vina, Boltz, and OpenMM where applicable. | **0.10.1 [patch] · Structure and unit fidelity.** Verify supported round trips, chemical identity, units, and explicit errors for unsupported input. **0.10.2 [patch] · Benchmark replay.** Pin tool releases and source records, then independently reproduce supported adapter and benchmark outputs within declared limits. |
| **0.11.x** | **0.11.0 [minor] · Constrained optimization and interoperability.** Qualify constrained multiobjective workflows, virtual populations, external validation, and supported SBML, SED-ML, and PEtab integration. Verify a complete workflow against independent reference evidence. | **0.11.1 [patch] · Constraint and ensemble replay.** Check accepted solutions against the stated constraints and analytical or independent expected results, including seeded population replay. **0.11.2 [patch] · Standard-format compatibility.** Verify supported format versions across independent tools, preserving quantities, parameter identity, and model semantics. |

The QSP scope in 0.8.0 retains LAT1/2, MCT1–10, TH, AADC, VMAT/VGLUT/VAMP,
DAT, MAO/ALDH, TTL/VASH/MATCAP, synuclein, and mitochondrial and lysosomal
pathways. Each enters the coupled reference case only after its component
contract and verification evidence are recorded.

### 0.4.4 import and storage qualification

- [patch] Measure import, replay, cached projections, and record storage on the
  same fixture and build settings as 0.4.3. Preserve complete archive payloads,
  native-precision values, concentration relations, and rejected-record order.

## Stable release and maintenance

- **1.0.0 [major]** Declare the stable public API and supported workflow scope.
  Require exact-revision compatibility and release checks, independent
  reproduction, downstream package resolution, and documented limitations.
  Qualify the supported research workflows before tagging the release.
- **1.0.1 [patch], conditional** Take the first confirmed stable-line
  correctness or compatibility fix. Reproduce it on 1.0.0 and require the
  regression test, unchanged stable contract, successful SemVer check, and
  verification against a fresh consumer.

## Atlas integration

Panacea owns pharmacological evidence, assay semantics and pharmacokinetic
research workflows. Aequitas owns physical quantities, Eunomia owns scalar
contracts, Asclepius owns biological-response laws, and Prometheus owns
generic species balances and reaction-network assembly. Use verified Atlas
providers for shared numerical capabilities.

Atlas registered Panacea and its cross-package reference consumer under
[Atlas ADR 0074](https://github.com/ryancinsight/atlas/blob/cb79024466dcf49632e3585da43f3d336850bfa9/docs/adr/0074-panacea-pharmacology-promotion.md).
The registration qualifies the provider boundary and dependency graph for
the recorded 0.5.2 source revision.
