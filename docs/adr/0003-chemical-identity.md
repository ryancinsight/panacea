# ADR 0003: registry-scoped chemical identity

Status: Accepted

Affinity records carry CompoundId rather than ambiguous names. Positive PubChem CIDs, canonical ChEMBL decimal accessions and full InChIKey block syntax are represented without allocation. The InChIKey validator checks layout only; it does not validate the hash, standard/version flags or existence. Do not collapse connectivity blocks, stereoisomers, salts or protonation states. Cross-registry equivalence must be explicitly supported by evidence, not inferred from label similarity. Actual structure parsing, canonicalization and molecular descriptors are deferred to a chemistry provider with independent RDKit comparisons. Synthetic fixtures are not real registry assertions.
