# Gap audit · 0.2.0

| Gap | Evidence or exit criterion |
| --- | --- |
| Free-text assay context | ADR 0005 and the public API tests cover absent context, invalid values and full reported conditions. |
| Assay comparability and uncertainty | Preserve source qualifiers before comparing measurements. Add uncertainty with independent fixtures. |
| Numerical qualification beyond the analytical PK reference | Qualify against independent observations and record scalar error bounds before generalizing the model. |
| Atlas promotion | Atlas ADR 0056 requires a named first consumer and interface, an ownership audit, an accepted contract, and an acyclic architecture check. Generic species reaction-network laws are Prometheus's responsibility under ADR 0058. Asclepius owns biological-response laws under ADR 0028. |
| Registry distribution | Panacea uses a pinned Aequitas Git revision and Eunomia 0.12.1 from crates.io. Establish a publishable provider graph before tagging a registry release. |
