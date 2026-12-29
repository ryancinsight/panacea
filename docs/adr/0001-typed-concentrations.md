# ADR 0001: Aequitas owns concentration dimensions

Status: Accepted

Panacea uses Aequitas `MolarConcentration` with canonical mol/m³ storage.
Aequitas converts input units. Measure discriminants retain assay semantics.
A Ki and a Km have the same dimensions but distinct meanings. The affinity
record is generic over the Eunomia `RealField` scalar with f64 as its default
([ADR 0002](0002-eunomia-scalar-contract.md)). See
[provider resolution](0006-qualified-affinity-evidence.md#provider-resolution)
for the registry requirements.

## Revision of 2026-12-04

Originally the record used f64 and Aequitas came from
Git commit `4a3dd1d4cf79771c9d8af6c3540d80e47d3ba3b3`. ADR 0002 made
[the record generic](https://github.com/ryancinsight/panacea/blob/09a944d58829bece11f5cfe455ca912bea3eef01/crates/panacea-core/src/affinity.rs#L25)
over Eunomia’s scalar bounds. The [0.3.0 manifest](https://github.com/ryancinsight/panacea/blob/9175099e18791008b5109f0aa2d52f0e9d35b92c/Cargo.toml#L13-L14)
records the switch to crates.io under ADR 0006.
