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

## Ordered composition

For [issue 54](https://github.com/ryancinsight/panacea/issues/54),
[PR 66](https://github.com/ryancinsight/panacea/pull/66) brought the
fused Asclepius 0.6 provider to both crates through crates.io. A local
copy of the arithmetic would create a second rounding contract.
Documenting the previous split alone would leave a positive response
unresolved for some inputs. The shared provider keeps the Aequitas
quantity and Eunomia scalar types intact.

`panacea_response::expected_kill(&panel)` calls `panel.expected_kill()`
and translates its errors. Validate all records before composition, even
after a unit effect. Zero effects are neutral. Return zero if all
effects are zero. Otherwise start with the first positive probability
and feed each subsequent positive effect to `IndependentInsults::<2>`
in order. Reconstructing checked probabilities from borrowed records
costs a second linear pass and avoids an N-element scratch array.
For K positive effects the fold uses max(K−1, 0) pair calls,
constant stack space and no heap. The separate duplicate-agent
check still takes up to N(N−1)/2 identity comparisons.

For current total c and next effect p, let h = max(c,p), l = min(c,p).
Asclepius computes `fma(round(1 − h), l, h)`. In real arithmetic,
$1 - (h + (1-h)l) = (1-c)(1-p)$, proving the survival identity by
induction. Each provider call starts from zero, so its first update
reproduces the running total exactly. Zero is neutral and one absorbing.
Under round-to-nearest with gradual underflow the result cannot fall
below h. A sole positive effect survives exactly. For the least
subnormal q the exact pair union $2q-q^2$ rounds to $2q$.
`UnresolvedPositiveResponse` guards a positive panel returning zero.

[Joint interval corners](joint-exposure.md#numerical-enclosure) and
[course samples](response-course.md) use the same ordered pairs.
Compare native predictions for the same represented marginals. Interval
bounds additionally include outward rounding. Neither permutation
invariance beyond a pair nor correctly rounded arbitrary products is
guaranteed.

Let ε be machine epsilon and y the final computed result. For a pair
returning r, the rounded complement contributes at most εl/2 and the
FMA at most εr/2 + q/2. Since l ≤ r ≤ y and the exact update has slope
1 − p in [0,1], the total absolute error is at most
$(N-1)(\epsilon y + q/2)$ on represented inputs.

## Independent verification

The course regression fixes each concentration at EC50 and sets its
ceiling to twice the desired probability. For marginals a/D and b/D,
there are aD + (D−a)b killed outcomes among D². Round the integer count
once and scale by an exact power of two. Both orders of (1,3) test
overlap at D = 2²⁰ and 2⁴⁰. For (17,53) at D = 2²⁰ and 2⁴⁹ respectively,
rounding the product before addition would give one ulp too much.

The panel regression uses the six decimal examples in issue 54. To
regenerate their expected bits, round each input to its native format,
multiply survival fractions exactly and choose the nearest encoding
with ties to even. The binary64 conversion below only locates the
neighborhood for these positive, normal results.

```python
from fractions import Fraction
from math import prod
from struct import pack, unpack

def reference(fmt, effects):
    width = len(pack(fmt, 0))
    def bits(x):
        return int.from_bytes(pack(fmt, x), "big")
    def value(i):
        return Fraction(unpack(fmt, i.to_bytes(width, "big"))[0])
    exact = 1 - prod(1 - value(bits(x)) for x in effects)
    i = bits(exact)
    return hex(min((i-1, i, i+1), key=lambda j: (abs(value(j)-exact), j % 2)))

for effects in [(1e-6, 3e-6), (1e-5, 2e-5, 3e-5), (1e-3, 1e-3), (1e-9, 2e-9)]:
    print(reference(">f", effects))
for effects in [(1e-12, 5e-13), (1e-17, 1e-17)]:
    print(reference(">d", effects))
```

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
    cargo test --locked -p panacea-response --test panel --test course --test joint
