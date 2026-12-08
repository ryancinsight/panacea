# ADR 0001: Aequitas owns concentration dimensions

Status: Accepted

Panacea uses Aequitas MolarConcentration with canonical mol/m³ storage. Input units are converted through Aequitas, never a duplicated scale table. Measure discriminants retain assay semantics; a Ki is not interchangeable with a Km merely because dimensions coincide. The affinity record is generic over the Eunomia RealField scalar with f64 as its default (ADR 0002). Aequitas resolves from crates.io under the exact requirement `=0.5.0` (ADR 0006).

Revision 2026-12-04: The record was concrete f64 and Aequitas was pinned to
Git commit 4a3dd1d4cf79771c9d8af6c3540d80e47d3ba3b3, with registry
availability as a separate release gate. ADR 0002 made the record generic
once Eunomia's scalar bounds were verified (09a944d58829, affinity.rs:30).
ADR 0006 moved Aequitas to crates.io because Cargo removes a Git source
when packaging and the published archive differs from the Git tree
(9175099e1879, Cargo.toml:13). The registry gate is therefore met.
