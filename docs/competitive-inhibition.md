# Competitive enzyme inhibition

Panacea maps point inhibition evidence K_i and substrate Michaelis
evidence K_m to relative initial-rate activity for reversible competition.
Aequitas owns concentration dimensions and Eunomia owns scalar arithmetic.
Asclepius owns downstream biological response laws. This increment
qualifies one enzyme and one substrate at a time.

## Contract and representation

With free substrate S > 0, nonnegative free inhibitor I, and positive
K_i and K_m, the ordinary rate is V_max S/(K_m + S). Competition changes
its denominator to K_m(1 + I/K_i) + S. Cancelling the common positive
numerator gives two dimensionless fractions:

    B = K_m + S
    H = K_m I / K_i
    remaining = B / (B + H)
    inhibited = H / (B + H)

The fractions add to one in exact arithmetic. Zero inhibitor gives
(1, 0). For positive inhibitor, the inhibited fraction increases with I
and decreases with S. At S = 0 both unnormalized rates vanish, so their
ratio is undefined and the API returns an input error. The caller
supplies free concentrations and matches the records to the reaction
site and initial-rate conditions.

The constructor borrows both complete affinity records with their
assays, provenance and uncertainty. It validates their endpoints and
rejects censoring. The K_i assay must report competitive inhibition
and exactly one substrate whose identifier matches the K_m compound.
Both records must identify the same target. When both report
temperature or pH, the paired values must agree. Missing context remains
available in the original evidence. Callers establish compatibility of
additional conditions and applicability of the mechanism. The
calculation uses the central values.

Forming the inhibitor ratio directly can overflow even when both
output fractions are representable. Panacea reuses the positive scaling
arithmetic from the brain barrier. It holds B and H as native
significands with binary exponents, divides the smaller weight by the
larger, and rounds that ratio r to the native lattice. This bounds r by
one and the final denominator by two. It gives the smaller activity
fraction r/(1 + r) and the larger 1/(1 + r). When r is at most one
scalar epsilon, the fused expression r − r² omits the positive
remainder r³/(1 + r). Its relative truncation error is r², below
normal roundoff in this interval. Forming the larger complement on
this branch preserves the rounding boundary near one. Keeping the
smaller fraction independently preserves it when the larger rounds to
one.

A binary64 input exponent lies between −1074 and 1023. Every exponent
and alignment offset formed by these fixed operations fits within
10,000 in absolute value. There is no subtraction of similar
concentrations. Scaled products, divisions and positive alignment
each round at most once on the significand lattice. The ordinary
relative test allowance of eight scalar epsilons covers these
operations, the final division, reference rounding and unit
conversion. Subnormal references use exact lattice cases, including a
nonzero tail at each saturation direction and the adjacent value
below one. For r = 3ε/8, the r² correction crosses the half-spacing
threshold for the smaller fraction, while the larger rounds to
1 − ε/2.

## Reference

Wang et al. report 18 ± 1.6 nM for sitagliptin inhibition of cloned
human DPP4 at 37 °C in Table 2, a mean and standard deviation across
12 experiments. The study derives K_i from initial-rate IC50 values
under competition. It reports 209 ± 18 µM for the Gly-Pro-pNA K_m over
three experiments in the adjacent Results paragraph. The replay
retains that spread in assay notes, outside the table’s mean and
standard deviation annotation. The inhibition protocol uses pH 7.4
and 120 and 1000 µM substrate. See the
[primary study](https://doi.org/10.1186/1471-2210-12-2).

The fixture uses [sitagliptin CID 4369359](https://pubchem.ncbi.nlm.nih.gov/compound/4369359),
[Gly-Pro-pNA CID 4297684](https://pubchem.ncbi.nlm.nih.gov/compound/4297684)
for the named substrate parent, and [human DPP4 P27487](https://www.uniprot.org/uniprotkb/P27487/entry).
The salt and lot remain unspecified. At 18 nM free inhibitor the
calculated inhibited fractions are 209/538 and 209/1418 at the two
reported substrate levels, respectively. At S = K_m and I = 2 K_i
both fractions equal one half. These are independent rate-ratio
predictions from the reported central parameters. The replay also
cross-multiplies integer references and checks failure cases in both
native precisions.

```sh
cargo test --locked -p panacea-core --no-default-features --test competitive_inhibition
```
