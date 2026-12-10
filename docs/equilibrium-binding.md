# Single-site equilibrium target engagement

This first 0.7.0 increment maps a qualified dissociation constant and an
explicit free ligand concentration to equilibrium occupancy. Panacea owns
the affinity, compound and target identities, and mapping from exposure to
engagement. Aequitas owns quantities and Eunomia supplies native arithmetic.
[Asclepius owns biological response contracts](https://github.com/ryancinsight/asclepius/blob/66a9a80a93dffee9ec3b6b1420de773164a14fa0/crates/asclepius/src/contract/response.rs).
The occupancy is a site fraction. Functional inhibition, efficacy and
downstream response require separate evidence and laws.

## Contract and representation

For reversible one-to-one binding at equilibrium, write
K_d = [R][L]/[RL], with free ligand concentration L prescribed by the
caller. The total receptor is R + RL. Substitution gives the occupied
fraction θ = L/(K_d + L). K_d is finite and strictly positive and L is
finite and nonnegative. The derivative K_d/(K_d + L)² is positive,
θ(0) = 0, θ(K_d) = 1/2 and θ approaches one with increasing L.
The contract assumes an independent binding site and equilibrium.
Applications supply site-specific free concentration. Total dose,
total concentration and free concentration are distinct inputs.

The model borrows the complete affinity record, including its assay
representation and uncertainty, in one reference. It validates the
record and accepts only a K_d point. Other endpoints and every censoring
direction have explicit errors because their numbers have different
semantics. An estimate with reported uncertainty gives the occupancy at
its central value while the original uncertainty remains accessible.
Computing occupancy bounds or a distribution requires a separate
uncertainty interpretation. All evidence categories retain their labels.

The direct quotient can overflow the denominator for finite inputs.
Instead let r be the smaller concentration divided by the larger one.
Then r lies in [0, 1], and s = r/(1 + r) is the smaller of the occupied
and unoccupied fractions. Return s when L ≤ K_d, and 1 − s otherwise.
Forming the smaller complement before the final subtraction preserves
resolution near saturation. In particular, computing 1/(1 + r) there
can round the denominator to one before an observable occupancy change.
Zero ligand returns positive zero.

For IEEE binary32 and binary64, each normal operation on the smaller
fraction contributes at most one unit roundoff. The logarithmic
sensitivity of r/(1+r) to r is 1/(1+r) ≤ 1. The smaller normal fraction
therefore stays within the three-operation roundoff bound before
complementation. Complementation adds one rounding and cannot amplify
the relative error of s because s ≤ 1/2. For a subnormal smaller
fraction, rounding the concentration ratio contributes at most half a
subnormal spacing. The difference between r and r/(1+r) on that scale is
less than half a spacing, so the absolute error stays within one
subnormal spacing. The implementation computes at the selected precision.

## Measured reference and replay

The measured point is acetazolamide binding to recombinant human
carbonic anhydrase II. Table 2 reports K_d = 46 nM by isothermal
titration calorimetry at pH 7 and 37 °C. The article reports approximate
twofold ITC uncertainty. The fixture keeps that statement in the assay
notes because the source supplies no compound-specific standard error
or confidence interval. See the [primary study](https://doi.org/10.1155/2014/638902),
[PubChem CID 1986](https://pubchem.ncbi.nlm.nih.gov/compound/1986) and
[UniProtKB P00918](https://www.uniprot.org/uniprotkb/P00918/entry).

| Given free ligand (nM) | Predicted occupancy |
| ---: | ---: |
| 0 | 0 |
| 23 | 1/3 |
| 46 | 1/2 |
| 138 | 3/4 |

These challenge concentrations and expected fractions are derived
calculation cases. The measured quantity is the assay's K_d.
The replay exercises Aequitas conversion from 0.046 µmol/L and supplies
the equivalent challenge values independently in SI. Separate references
exercise the exact integer ratio, floating-point ties near half
occupancy and saturation, finite extremes, malformed and censored
evidence, and preservation of an inline or borrowed assay.

```sh
cargo test --locked -p panacea-core --no-default-features --test equilibrium_binding
```
