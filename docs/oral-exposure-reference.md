# First-order absorption and unbound plasma exposure

Panacea owns the pharmacokinetic model and its observed quantities. Aequitas
owns dimensional quantities and Eunomia owns native scalar arithmetic.
Horae advances the system through its existing `ExplicitSystem` contract.
The same two first-order rates underlie the published Bateman concentration
reference. [Garrett, 1994](https://pubmed.ncbi.nlm.nih.gov/7815308/)

A single initial amount enters a depot. A positive constant plasma volume
$V$ and a time-independent unbound fraction $f$ in $[0,1]$ characterize the
observation. The caller supplies these assumptions as the named fields of
`OralRates`, each an Aequitas `FirstOrderRateConstant` in s⁻¹. The four
states are depot amount $D$, plasma amount $P$, cumulative
eliminated amount $E$, and cumulative unbound plasma exposure $U$.

$$
D'=-k_a D,\qquad P'=k_a D-k_e P,\qquad
E'=k_e P,\qquad U'=fP/V.
$$

Amounts use mol, rates use s⁻¹ and $U$ uses mol·s/m³. The public observation
reports $fP/V$ and the corresponding concentration-time quantity. The three
amount derivatives sum to zero in exact arithmetic. At any zero amount the
transport derivative is nonnegative. Exposure increases when $fP>0$ and
continues to accumulate at zero elimination. The integrator chooses the step
and owns positivity of its intermediate and accepted states.

The fixed-volume concentration system remains the appropriate general-purpose
topology. This amount-based model uses fixed-size state because elimination
and the concentration-time integral are ledgers rather than compartments.
Adding volume-scaled compartments for the ledgers would assign a volume to
exposure and require extra conversions. Computing exposure from eliminated
amount alone would be singular at zero elimination. The evaluator performs
no allocation and uses the same scaled product and quotient as the existing
compartment flow when the unbound amount would round below the normal range.
Malformed state, invalid inputs and unrepresentable derivatives produce typed
errors. A failed evaluation leaves the entire output untouched.

## Verification

With one mol initially in the depot, $t=1$ s, $k_a=1$ s⁻¹, $V=2$ m³ and
$f=1/2$, write $q=e^{-1}$. The depot retains $q$ mol. With $k_e$ equal to
0, 1 and 2 s⁻¹, plasma amounts are $1-q$, $q$, and $q-q^2$ respectively.
The missing amount equals $E$. The respective exposures are $q/4$,
$E/4$, and $E/8$. These follow from integrating the first-order equations
and also cover the repeated eigenvalue without evaluating a difference of
nearly equal exponentials. The fixtures represent an abstract tracer.

For the verification grid, evaluate the exact classical RK4 polynomial
$R(hA)$ of the four-state matrix with rational coefficients, then apply it
16 times with $h=1/16$ s. This provides a discrete reference independent of
the production evaluation and stepping code. In the three fixtures the
polynomial has nonnegative coefficients as a matrix, conservative amount
columns and an exposure row increase of at most $h/4$ per unit amount. Its
induced one-norm is at most $1+h/4$, so propagation over the grid has norm
less than two. Starting with one mol, exact stage amounts are nonnegative
and sum to one. The rounded states stay inside magnitude two under the
roundoff bound below.

The stage rates are scaled by dyadic coefficients, with a single rounded
subtraction for the plasma derivative. Each state receives at most three
fused stage updates and four fused final updates. Bound the local error
by $16\epsilon$ per coordinate, including the rounded RK4 weights and rate
subtraction. This also follows by bounding the coefficient sum of each
stage by one and the infinity norm of $hA$ by $3/16$. Propagating four
coordinate bounds over the grid gives $(128\cdot16+2)\epsilon$, including
rounding the reference. The largest exact discrete-to-continuous difference
is below $6\cdot10^{-7}$ in these fixtures. Test both reference values in
both native precisions. Exact dyadic derivatives, negative states, range
boundaries and two explicit steps provide separate entry-point checks.

This is the first 0.6.0 development increment. The later PBPK checks require
free brain exposure, barrier competition and metabolite accounting.
