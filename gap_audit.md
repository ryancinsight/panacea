# Gap audit · 0.3.0

| Gap | Evidence or exit criterion |
| --- | --- |
| Free-text assay context | ADR 0005 and the public API tests cover absent context, invalid values and full reported conditions. |
| Affinity uncertainty and assay comparability | Qualified concentrations preserve the reported form. Source ingestion and comparability move to 0.4.0 after the active 0.3.x qualification work. |
| Numerical qualification beyond the analytical PK reference | Use the analytical PK boundary gate in 0.3.2. Require independent observations before claiming generalization beyond the reference model. |
| Atlas promotion | Atlas ADR 0056 requires a named first consumer and interface, an ownership audit, an accepted contract, and an acyclic architecture check. Generic species reaction-network laws are Prometheus's responsibility under ADR 0058. Asclepius owns biological-response laws under ADR 0028. |
| Registry distribution | The crate archive builds with Aequitas 0.5.0 and Eunomia 0.12.1 from crates.io. Registry publication and the post-publication consumer check remain separate release steps. |

## Active qualification gap

The v0.3.0 measurements below characterize their original workloads.
The [0.3.1 checklist](CHECKLIST.md#active-patch) requires a fixed corpus,
matched timing runs with recorded spread, and shared-context layout
accounting in both precisions. The [roadmap](docs/ROADMAP.md) owns future
patch scopes and exit gates.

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
