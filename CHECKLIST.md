# Checklist · 0.4.0

Source baseline: 0.3.2 with late-decay qualification at
`48dd06438023401751d3cf61f0ecd96e70564006`.
Patch scopes and gates live in the [roadmap](docs/ROADMAP.md).

## Evidence ingestion

- [x] [minor] Qualify one ChEMBL literature binding observation and verify its release, document, assay, molecule, and target identities.
- [x] [minor] Preserve the reported value, unit, relation, and quality flags. Verify missing conditions and distinguish assay taxonomy from target taxonomy.
- [x] [minor] Round-trip raw source records and typed values through a versioned file archive in both native precisions.
- [x] [minor] Verify mismatch, unsupported interpretation, invalid scalar, schema, and write-error paths.
- [x] [minor] Measure import, cached projection, and archive writing while retaining the default `no_std` core.
- [ ] [minor] Verify hosted CI and the crate artifact on the exact integration revision before release.

Next patch target: [0.4.1 import validation](docs/ROADMAP.md#planned-pre-10-lines).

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
- [ ] [arch] Qualify Atlas registration under ADR 0056, including an agreed first consumer and reviewed ownership boundary.
- [ ] [minor] Publish a qualified registry release and verify resolution from crates.io.
