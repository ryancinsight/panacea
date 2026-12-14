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

With multiple positive effects Asclepius 0.6.0 uses the statically dispatched
IndependentInsults strategy over a fixed-size stack array of validated
probabilities. Aequitas owns the exposure and dimensionless outcome
quantities. Eunomia owns the native precision. Panacea validates and
associates the pharmacological observations. Affinity, occupancy,
enzyme turnover and half-effect concentration describe distinct
endpoints. The calculation gives an independence reference at the
recorded exposures.

The provider accumulates the union as $h + (1-h)\ell$ with
$h = \max(c, p)$ and $\ell = \min(c, p)$, starting from zero, instead
of subtracting a rounded survival product from one. For IEEE
round-to-nearest arithmetic on the unit interval, the rounded
complement and the fused result each add at most half of machine
epsilon in absolute error, and each step propagates an earlier error
with a factor of at most one. The forward error relative to the exact
effect of the represented inputs is therefore at most $(N-1)\epsilon$,
within the earlier $(2N+1)\epsilon/2$ bound. Every step is at least
its larger input, so positive effects cannot produce zero expected
kill. The `UnresolvedPositiveResponse` diagnostic remains as a guard.

[Joint exposure intervals](joint-exposure.md) use the same pairwise
independent response and its per-step error bound.

For observations, use `panacea_response::expected_kill(&panel)` to
select the same fused strategy as modeled trajectories. Both paths
validate the same panel through panacea-core. With two least positive
subnormal effects and one zero, both paths return twice the least
positive value. On Asclepius 0.5 the registry method returned
`BlissError::UnresolvedPositiveResponse` there.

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
