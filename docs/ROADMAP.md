# Incremental roadmap
Each milestone requires a scoped capability and an evidence gate. The 0.1 series established the initial contracts. Public API changes from 0.2.0 onward advance the pre-1.0 minor version, with compatibility changes recorded in the changelog.
- 0.1.0–0.1.4: evidence contract, Aequitas units, Eunomia scalars, compound identity, and molecular target identity.
- 0.2.0: [structured assay conditions](adr/0005-structured-assay-context.md) and a migration for existing affinity observations.
- 0.3.0: [affinity uncertainty, measurement qualifiers and shared assay storage](adr/0006-qualified-affinity-evidence.md), with registry-compatible packaging.
- Next evidence increments: source ingestion, provenance validation, serialization, and reproducible fixtures. Then qualify binding, inhibition, transport and enzyme kinetics against measured evidence.
- 0.3.x: compartment mass balance, stoichiometry, conservation and stiff integration using verified Atlas providers.
- 0.4.x: PBPK, absorption, elimination, unbound plasma and brain exposure, BBB competition, metabolites; reference comparisons with PK-Sim/MoBi.
- 0.5.x: target engagement, pharmacodynamics, receptor feedback, drug interactions and exposure uncertainty.
- 0.6.x: Parkinson QSP: LAT1/2, MCT1–10, TH, AADC, VMAT/VGLUT/VAMP, DAT, MAO/ALDH, TTL/VASH/MATCAP, synuclein, mitochondrial and lysosomal pathways; validate components before coupling.
- 0.7.x: identifiability, Bayesian inference, competing causal hypotheses, held-out data.
- 0.8.x: molecular structure and docking adapters, affinity benchmarks, repurposing, molecular design; compare RDKit, Vina, Boltz and OpenMM by capability.
- 0.9.x: constrained multiobjective optimization, virtual populations, external validation and interoperability (SBML/SED-ML/PEtab).
- 1.0.0: stable contracts, independently reproducible validated scope, documented limits; research use only.

## Atlas integration

Panacea owns pharmacological evidence, assay semantics and pharmacokinetic
research workflows. Aequitas owns physical quantities, Eunomia owns scalar
contracts, Asclepius owns biological-response laws, and Prometheus owns
generic species balances and reaction-network assembly.

Atlas registration depends on its
[new-construction promotion contract](https://github.com/ryancinsight/atlas/blob/efb7538e6293845e105e41f6ca817abca431d9d0/docs/adr/0056-new-construction-promotion-path.md).
Identify the first cross-package consumer and review its interface, ownership
boundary, and acyclic dependency verification before adding the Panacea
gitlink and stack metadata.
