# ADR 0004: molecular target identities

Status: Accepted

Use registry-scoped borrowed UniProtKB identifiers and explicit NCBI taxonomy. The grammar follows https://www.uniprot.org/help/accession_numbers and https://www.uniprot.org/help/alternative_products . Preserve unspecified isoform separately from explicit isoform 1. A gene is not a protein binding target. Complex Portal CPX numeric identifiers distinguish complexes from single proteins; registry membership and subunit stoichiometry are not inferred. Target taxonomy describes the assayed protein, not the expression host. Crosswalks, accession history, sequence-versioned variants, conformations and binding sites require separate evidence and later sprints. Synthetic tests establish grammar and identity separation, not biological annotation correctness. No dynamic dispatch or allocation is introduced.

## 0.3.1 implementation refinement

The private short and long variants borrow fixed-width byte arrays. The
variant supplies the accession width and stores the parsed isoform alongside
the thin reference. Construction checks only the two legal separator offsets.
A separator at either offset is ASCII, so its following index is a UTF-8
character boundary. The accession grammar rejects a separator at any other
offset. Canonical decimal parsing preserves the existing suffix rules.

The public accessor returns the original borrowed accession. Safe UTF-8
validation adds work when reading a previously parsed identifier. The compact
representation saves eight bytes per identity on the measured target and
improves the measured combined parse-and-read path. The same accessor signatures,
equality, field-wise hashing, and debug output preserve caller behavior.
See the [measured trade-off](../../gap_audit.md#031-validation-qualification).
