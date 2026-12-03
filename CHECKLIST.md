# Checklist · 0.3.2

Source baseline: 0.3.1 at `069fbe2ef1d78e37f4f06b368f6b5813887370df`.
Future patch scopes and gates live in the [roadmap](docs/ROADMAP.md).

## Active patch

- [x] [patch] Reproduce the draft's subnormal product regressions and the remaining elimination and concentration midpoint errors.
- [x] [patch] Derive the underflow rounding rule and verify native-scalar output against analytical and independent fixtures.
- [x] [patch] Verify signed zero, adjacent values, saturation, concentration overflow, and balance in both native precisions.
- [x] [patch] Record ordinary, zero-rate, and subnormal evaluation costs and model/state storage.
- [ ] [patch] Verify the packaged archive and exact integration revision before release.

The 0.3.1 hosted integration run passed. The next planned capability is
[0.4.0 evidence ingestion](docs/ROADMAP.md#planned-pre-10-lines).
A 0.3.3 patch remains available for a confirmed compatibility or packaging defect.

## Completed work and later gates

- [x] [patch] Qualify the bootstrap, Aequitas, Eunomia and chemical identity contracts through v0.1.3.
- [x] [patch] Qualify v0.1.4 target identity syntax and taxonomy separation through hosted CI.
- [x] [minor] Implement structured assay evidence and document the pre-1.0 migration in ADR 0005 and the changelog.
- [x] [minor] Verify assay value domains, two native precisions, and the public affinity entry point.
- [x] [minor] Integrate the analytical PK reference and verify its 14-test workspace and runnable example.
- [x] [minor] Preserve affinity concentration uncertainty and limit qualifiers.
- [x] [minor] Verify inline and borrowed assay storage, parser equivalence, and validation in native precision.
- [x] [minor] Resolve the Aequitas registry dependency and verify the packaged core with an independent consumer.
- [ ] [minor] Ingest reported evidence using the qualified concentration and assay contracts.
- [ ] [minor] Verify identities and crosswalks against registries, including variants, binding sites, and complex stoichiometry.
- [ ] [minor] Acquire independently verified PK and assay-specific affinity data.
- [ ] [minor] Qualify the exploratory model against mass-balance and independent evidence criteria before calibration.
- [ ] [arch] Qualify Atlas registration under ADR 0056, including an agreed first consumer and reviewed ownership boundary.
- [ ] [minor] Publish a qualified registry release and verify resolution from crates.io.
