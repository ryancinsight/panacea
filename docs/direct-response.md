# Direct pharmacodynamic response

The optional pharmacodynamics feature in panacea-core qualifies CellKillFit.
The workspace crate panacea-response binds the fit to Asclepius and evaluates
DirectCellKill::predict at a typed concentration. Each curve borrows one fit
and stores the three validated provider parameters. No allocation or dynamic
dispatch is required. Keep predicted records on the originating assay basis
when using CellKillPanel. The caller must establish comparable conditions
and treatment independence before interpreting a Bliss reference.

## Contract and ownership

For a treatment-attributable maximum m in (0,1], a positive slope h and
point EC50 k, the response at concentration c ≥ 0 is

$$p(c)=m\,c^h/(k^h+c^h).$$

The control has p(0) = 0. The midpoint has p(k) = m/2, even if m is less
than one. The odds p/(m-p) increase as (c/k)^h. The
[provider decision](https://github.com/ryancinsight/asclepius/pull/150)
assigns this calculation to Asclepius. A radiation dose, affinity,
inhibitory threshold or censored concentration cannot serve as this EC50.
Panacea requires a functional assay, named agent, specimen, control and
source. It retains optional taxon and parameter uncertainties. Predictions
carry their exposure and predicted status. The [bounded exposure API](bounded-exposure.md)
propagates explicit concentration intervals at fixed parameters. Parameter
uncertainty, clinical efficacy and synergy remain outside this model.
The [response course](response-course.md) evaluates the same fixed fit
at a series of modeled concentrations.

Asclepius 0.6.0 is pending publication. The adapter is a non-publishable
workspace member pinned to Git. Keeping the pin here preserves the registry
graph of panacea-core and avoids copying a response law. Core uses Aequitas
0.5 and Asclepius 0.5 for Bliss. The direct provider requires Aequitas 0.6.
At that seam both Aequitas versions use mol/m³ for concentration and one
for dimensionless values. Reconstruct those quantities from the same
Eunomia scalar without rescaling or changing precision. The [typed bridge](../crates/panacea-response/src/direct/units.rs)
checks both unit scales at compile time and tests micromoles per liter
in both precisions. Move to one
registry graph after compatible Asclepius, Aequitas and PK dependencies
are available and their public types have been qualified together.

## Independent software reference

The [synergy 1.0.0 Hill model](https://synergy.readthedocs.io/en/latest/api/single/hill.html)
provides a separate implementation. Use two assumed parameter sets with
different slopes, ceilings and midpoints. The Rust replay supplies EC50 in
mol/L and evaluates the curves in µmol/L. The software reference uses
µmol/L throughout. For the combination, pass survival curves into Bliss
and complement the resulting survival. These are synthetic predictions.

```sh
uv run --no-project --with synergy==1.0.0 python - <<'PY'
from synergy.single import Hill
from synergy.combination import Bliss
import numpy as np

x = np.array([0., .0625, .25, .5, 1., 2., 4., 8., 16.])
survival = []
for c, h, m in [(2, 1.5, .875), (.25, 2, .625)]:
    print(Hill(E0=0, Emax=m, h=h, C=c).E(x).tolist())
    survival.append(Hill(E0=1, Emax=1-m, h=h, C=c))
pair = Bliss(drug1_model=survival[0], drug2_model=survival[1])
print((1 - pair.E_reference(x, x)).tolist())
PY
cargo test --locked -p panacea-response --test direct
```

For example, at 2 µmol/L the effects are 0.4375 and 0.6153846153846154
and the expected joint effect is 0.7836538461538461. The tests use
absolute probability errors. For positive concentrations in this grid,
the absolute log ratio is at most ln(64), slope at most two and the
derivative with respect to log odds at most 1/4. With two ulps assumed
per native transcendental, unit conversions and ratio rounding contribute
at most 4 epsilon in the log ratio, the logarithm another 8 epsilon,
and slope multiplication at most 1 epsilon in log odds. After applying
the derivative bound this costs at most 6.25 epsilon. The remaining
exponential, division, ceiling multiplication and rounded software
reference fit within the 12 epsilon test budget on this grid. The Bliss
map is 1-Lipschitz in each input. Allowing 24 epsilon for the two inputs
and 8 for combination arithmetic and the independent survival calculation
gives 32 epsilon. These budgets describe this comparison only. The
provider separately checks exact integer ratios and range extremes.
