# Compartment integration reference

The test uses two well-mixed compartments of volumes 2 and 4 m³ and one
solute. Equal clearances $Q$ in opposite directions conserve the amount
$2C_1+4C_2$. The concentration matrix is

$$
A=Q
\begin{pmatrix}
-1/2 & 1/2 \\
1/4 & -1/4
\end{pmatrix}.
$$

For an initial state $(4+a,4-a/2)$ in mol/m³, the solution is
$(4,4)+a(1,-1/2)\exp(-\lambda t)$, where $\lambda=3Q/4$ in s⁻¹.
The two test cases use the public Panacea evaluator and actual Horae
steppers. The implicit test obtains the Jacobian columns by evaluating
the linear, time-independent transport model on the two unit concentration
vectors. The closed form and the residual below are derived independently
of that adapter. The release provides the explicit compartment system API.

## Fourth-order refinement

Set $Q=4$ m³/s and $a=1$ mol/m³. Run classical RK4 to 1 s with
$n=2,4,8$ equally spaced steps. Its exact-arithmetic fast-mode amplitude is
$R(-3/n)^n$, where $R(z)=1+z+z^2/2+z^3/6+z^4/24$. Taylor's theorem gives
a one-step error of order $h^5$. The exact step matrix for this grid is
a convex combination of the identity and the volume-weighted equilibrium
projection because $0<R(-3/n)<1$. Its infinity norm is therefore one.
The accumulated error over a fixed interval is of order $h^4$.

| Steps | Discrete modal amplitude | Error against exp(−3) |
| ---: | ---: | ---: |
| 2 | 0.07476806640625 | 0.0249809980383861 |
| 4 | 0.0505309089522257 | 0.000743840584361730 |
| 8 | 0.0498207676506928 | 0.0000336992828289005 |

The modal references are rational powers. The continuous references are
rounded from 70-digit decimal exponentials. The error ratios for this
grid are about 33.58 and 22.07 and approach 16 under further refinement.
Test both concentrations and the exact end instant at each resolution.

For the roundoff bound, the analytical stage factors on the decaying
mode have magnitude at most one on this grid. Starting from concentrations
in $[3.5,5]$, even eight steps of the stated local bound keep all rounded
stage concentrations in $[3.4,5.1]$ in either native precision. The
ratio of any two operands within this interval is less than two.
Transport multiplies and divides by powers of two, and opposing rates
subtract exactly by Sterbenz's lemma. A fused update rounds by at most
$2\epsilon$ in this interval, where $\epsilon$ is the gap above one.
The matrix norm is 4 s⁻¹ and $h\le 1/2$, so the four stage-state rounding
bounds are $0,2\epsilon,4\epsilon,10\epsilon$. The weighted effect of these
stage errors is at most $22\epsilon/3$. Four final fused updates contribute
at most $8\epsilon$ and the rounded weights contribute at most $2\epsilon$.
The test uses the enclosing bound $(24n+4)\epsilon$ mol/m³, including
rounding the reference amplitudes and reconstructing the concentrations.

## Stiff steps

Set $Q=16$ m³/s, $a=1/32$ mol/m³ and take one step of 1/4 or 1/2 s.
The fast mode has $h\lambda=3$ or 6. Classical RK4 amplifies it by
$R(-3)=11/8$ or $R(-6)=31$. Backward Euler damps it by
$(1+h\lambda)^{-1}=1/4$ or $1/7$. Its one-step truncation error in the
first concentration is $a[(1+h\lambda)^{-1}-\exp(-h\lambda)]$.
The second concentration has half this absolute error. Expanding the
two factors at $h=0$ gives a leading one-step error of
$a(h\lambda)^2/2$.

For a computed endpoint $\hat y$, form the residual
$r=(I-hA)\hat y-y_{\mathrm{old}}$ directly from the amount balance.
The inverse of $I-hA$ has nonnegative entries and row sums equal to one.
Therefore its infinity norm equals one, and the error against the exact
backward Euler step is bounded by $\|r\|_\infty$. For this fixture,
subtracting close concentrations and scaling by powers of two gives
exact residual terms. The suite requires $\|r\|_\infty\le16\epsilon$ mol/m³
and adds $4\epsilon$ for reference rounding when checking state error.
The sum of the residual and analytical truncation bounds encloses the
error against the continuous solution.

The initial amplitude keeps Horae's explicit predictor inside the
nonnegative domain. With $a=1$ mol/m³ and $h\lambda=6$, the first predicted
concentration is −1 mol/m³. The evaluator rejects that predictor before
the implicit correction, even though the analytical backward Euler
endpoint is positive. The suite asserts this error. It qualifies these
linear transport steps and their error bounds. Nonlinear reaction Jacobians
and guarantees for arbitrary coupled steps are outside this reference.

Run with

```sh
cargo test --locked -p panacea-compartment-verification --test integration_qualification
```
