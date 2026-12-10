# Saturable transporter uptake

Panacea evaluates one-site, zero-trans initial substrate uptake from a qualified
assay fit. The donor concentration is expressed in mol/m³ and the rate is
expressed in mol/s on the fitted specimen basis. The caller supplies a positive
point estimate of the transporter’s half-saturation concentration, a finite
nonnegative capacity and its normalization basis. The $K_m$ record identifies
the transporter, substrate, method and source for both estimates. A capacity
uncertainty, when supplied, uses the same units and basis as the capacity.
The model borrows the fit and requires no allocation. With
`SaturableUptake::from_fit`, qualify the parameters once and then call
`rate_at` for each donor concentration under the stated assay conditions.

For donor concentration $C$, half-saturation $K>0$ and capacity $V\ge 0$,

$$
J(C) = V\frac{C}{K+C}, \qquad J'(C) = \frac{VK}{(K+C)^2}.
$$

On $C\ge 0$, the exact expression gives a nonnegative rate bounded by $V$,
with $J(0)=0$, $J(K)=V/2$, and a limit of $V$ as $C$ increases.
The uptake and brain-efflux models share the scaled product, sum and quotient
in Eunomia's native scalar precision. Aequitas owns the concentration and
amount-rate dimensions. The exponent split keeps a representable final result
from being lost when $VC$ or $K+C$ exceeds the scalar range. Materializing
the uptake caps rounding overshoot at the supplied capacity. The brain model
combines its scaled fluxes before materializing the net transfer.

An ordinary product followed by a division can overflow at both intermediate
operations. Computing the fraction first can underflow before multiplication
by a large capacity. The shared scaling handles both cases and keeps the
existing brain transfer expression in the same operation order. The model
rejects censored evidence, a different assay method, conflicting substrate
identities, missing capacity basis and negative or nonfinite numeric inputs.

## Published parameter replay

[Bentley et al. (2012), p. 1193, Kinetic Analysis of Bovine and Human GLUT1 in
Xenopus Oocytes](https://doi.org/10.3168/jds.2011-4430), reports five human GLUT1
assays with 2-deoxy-D-glucose and subtraction of uptake in water-injected
controls. The human transporter is [UniProt P11166](https://www.uniprot.org/uniprotkb/P11166/entry),
the substrate is [PubChem CID 108223](https://pubchem.ncbi.nlm.nih.gov/compound/108223),
and the expression host is [Xenopus laevis](https://www.ncbi.nlm.nih.gov/datasets/taxonomy/8355/names/).

The Results give $K_m=11.7\pm 3.6$ mM and $V_{max}=3947\pm790$ pmol
per oocyte per 15 min. The abstract reports a $K_m$ spread of 3.7 mM.
The replay follows the Results and records the spreads as reported. The
capacity estimate is $3947\cdot10^{-12}/900$ mol/s on a one-oocyte basis.
The original $K_m$ and capacity reported ranges are 7.9–17.8 mM and
2773–4914 pmol per oocyte per 15 min, respectively.

At 0, 5.85, 11.7, 23.4 and 46.8 mM, the central published estimates predict
rates of 0, $V/3$, $V/2$, $2V/3$ and $4V/5$. These reference values
come from analytical substitution of the means. The qualification covers
the rate law and unit conversion. Run it with
`cargo test --locked -p panacea-core --all-features --test transporter_kinetics`.
In vivo transport, reverse flux, multiple
sites, uncertainty propagation and assay time-course reconstruction are
outside the one-site initial-rate contract.
