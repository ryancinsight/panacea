# ADR 0001: Aequitas owns concentration dimensions

Status: Accepted

Panacea uses Aequitas MolarConcentration with canonical mol/m³ storage. Input units are converted through Aequitas, never a duplicated scale table. Measure discriminants retain assay semantics; a Ki is not interchangeable with a Km merely because dimensions coincide. The initial concrete f64 record is retained until generic scalar bounds are verified. Pin Aequitas to reviewed commit 4a3dd1d4cf79771c9d8af6c3540d80e47d3ba3b3. Registry availability and lockfile qualification remain separate release gates.

Revision 2026-12-04: Two clauses above are superseded. ADR 0002 replaced
the concrete f64 record with a generic record whose scalar defaults to f64.
ADR 0006 replaced the Aequitas Git pin with the crates.io `=0.5.0` release.
The ownership of concentration dimensions by Aequitas is unchanged.
