# Checklist · 0.3.1

Source baseline: 0.3.0 at `7a040082a6fb2796a8aea9cb81cb7f27fdc82b83`.
Future patch scopes and gates live in the [roadmap](docs/ROADMAP.md).

## Active patch

- [x] [patch] Record the v0.3.1 throughput baseline and fixed corpus for identifier and assay validation.
- [x] [patch] Verify parser acceptance and first-error equivalence on the corpus.
- [x] [patch] Measure inline and shared assay storage in both native precisions and account for the shared context.
- [x] [patch] Repeat throughput measurements under matching conditions and record spread, environment, and trade-offs.
- [x] [patch] Verify patch API compatibility and the locked test and package gates locally.

Hosted CI is required for the exact integration revision. The next planned
development increment is [0.3.2 analytical PK qualification](docs/ROADMAP.md#03x-patch-gates).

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

Hosted CI passed on the 0.3.0 source baseline. The 0.3.2 PK qualification follows the active 0.3.1 patch.
