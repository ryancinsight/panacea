# Panacea
Computational pharmacology and therapeutic discovery for Atlas. Research use only; no clinical dosing or efficacy claims.

The initial workspace separates assay evidence from predicted or assumed parameters. See [roadmap](docs/ROADMAP.md) and [engineering contract](AGENTS.md).
Run cargo test --workspace. The original dimensionless Parkinson feedback model is an exploratory reference, not calibrated PBPK/QSP. Import and qualification remain backlog items.

Chemical identity uses registry-scoped PubChem CIDs, ChEMBL accessions and full InChIKeys. Syntax validation is not registry verification or molecular equivalence. Registry crosswalks require cited source evidence.

Molecular targets use UniProtKB accession/isoform and NCBI taxonomy identities or Complex Portal identifiers. Gene IDs are distinct and cannot substitute for protein targets. Syntax checks do not establish registry membership or correct organism mapping.
