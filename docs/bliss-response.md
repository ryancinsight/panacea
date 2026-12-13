# Independent pharmacodynamic cell-kill response

Panacea couples matched monotherapy cell-kill observations to the
Asclepius independent-insult law through the optional
**pharmacodynamics** feature. Each borrowed panel describes one specimen,
functional assay protocol and source. Observations retain registry compound
identifiers or source-scoped labels, reported molar concentrations when available, uncertainty
as reported and evidence status. Each effect is a dimensionless,
treatment-attributable fraction of cells killed on the same control
basis. The expected combination applies at the corresponding
monotherapy exposures.

The panel requires at least two distinct treatment identifiers and
finite effects in the closed unit interval. A reported exposure must be
finite and nonnegative, and a treatment-free exposure has zero
attributable kill. Missing concentrations stay absent. Qualified
records share one context and specimen. The caller establishes that
the observations are comparable and resolves equivalent registry
identifiers or aliases before building a panel. Statistical
independence is a modeling assumption.

For independent lethal effects with monotherapy fractions $p_i$,
the probability of a cell surviving every treatment is the product
of the individual survival probabilities. Expected kill is

$$
p_{\mathrm{kill}} = 1 - \prod_i(1-p_i).
$$

Validate every record first. With no positive effects the union is empty.
With exactly one positive effect the union equals that effect, including
a positive subnormal. Returning this identity avoids cancellation from
rounding a complement twice. A malformed later record still fails.

With multiple positive effects Asclepius 0.5.0 uses the statically dispatched
IndependentInsults strategy over a fixed-size stack array of validated
probabilities. Aequitas owns the exposure and dimensionless outcome
quantities. Eunomia owns the native precision. Panacea validates and
associates the pharmacological observations. Affinity, occupancy,
enzyme turnover and half-effect concentration describe distinct
endpoints. The calculation gives an independence reference at the
recorded exposures.

For IEEE round-to-nearest arithmetic, each subtraction or multiplication
in the provider has absolute error at most half of machine epsilon on
the unit interval. Multiplication on that interval propagates at most
the sum of its operands' absolute errors. The forward error relative
to the exact effect of the represented inputs is therefore bounded by
$(2N+1)\epsilon/2$. Near zero, the rounded survival product can equal one
even when the exact product is smaller. The coupling reports an explicit
diagnostic when positive marginal effects produce zero expected kill at
the selected precision.

For [joint exposure intervals](joint-exposure.md), the separate workspace
adapter uses the pinned Asclepius 0.6.0 source. Its pairwise independent
response preserves small effects and supports a per-step error bound.

For observations, use `panacea_response::expected_kill(&panel)` to
select the same fused strategy as modeled trajectories. Both paths
validate the same panel through panacea-core. With two least positive
subnormal effects and one zero, the fused result is twice the least
positive value. The 0.5 registry method returns
`BlissError::UnresolvedPositiveResponse`. Even a nonzero result from
that method can have large relative error near zero.

## Independent verification

[Pomeroy et al., *Drug independence and the curability of cancer by
combination chemotherapy*](https://pmc.ncbi.nlm.nih.gov/articles/PMC9588605/)
give two analytical examples. Two monotherapies with 90% fractional
kill give 99% expected combination kill. Two with 50% each give 75%.
These are published model examples with unspecified compounds, exposures
and taxon. The Rust replay uses the source-scoped labels A and B
and preserves the missing exposure and taxon.

[synergy 1.0.0](https://doi.org/10.1093/bioinformatics/btaa826) gives
expected kills of 0.84 for monotherapy kills of 0.2 and 0.8, and 0.96
for two monotherapy kills of 0.8. Generate these software reference
predictions from a survival curve with a half-response concentration
of 1 µmol/L.

```sh
uv run --no-project --with 'synergy==1.0.0' python - <<'PY'
from synergy.combination import Bliss
from synergy.single import Hill

survival = Hill(E0=1, Emax=0, h=1, C=1)
reference = Bliss(drug1_model=survival, drug2_model=survival)
for exposures in [(0.25, 4), (4, 4)]:
    print(exposures, 1 - reference.E_reference(*exposures))
PY
```

To distinguish three-agent behavior, the independent integer oracle
enumerates the seven disjoint three-event states containing at least
one kill. A common 256-label population per agent gives an exact
denominator of $2^{24}$. The provider and the independently counted
result are exactly representable in both binary32 and binary64 on
this grid. The published examples use a four-epsilon absolute bound
to also account for conversion of decimal inputs and outputs.

Run the verification suite with this command.

    cargo test --locked -p panacea-core --features pharmacodynamics --test bliss_response
