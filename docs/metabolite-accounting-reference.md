# Primary metabolite accounting

The model extends the existing brain exposure tracer with one well-mixed
metabolite compartment. The first six Horae coordinates keep their original
values and meaning. In order, they track depot D, plasma P, cumulative
parent removal R, plasma exposure, brain B, and brain exposure. The three
appended coordinates are metabolite amount M, cumulative eliminated
metabolite W, and unbound metabolite exposure U. Amounts use mol and
exposures use mol·s/m³.

A constant molar yield y in [0, 1] sends a fraction of parent plasma removal
to the metabolite. Each converted parent molecule contributes one metabolite
molecule. The parent removal flux F is the existing k_e P, including both
converted and unconverted parent. With metabolite first-order elimination rate k_m,
volume V_m, and unbound fraction f_m, the added equations are

    M' = yF − k_m M,   W' = k_m M,   U' = f_m M / V_m.

The reported unconverted parent amount is (1 − y)R. The conserved ledger
in molar tracer equivalents is D + P + B + (1 − y)R + M + W. In exact
arithmetic the parent live pools lose F, the unconverted parent ledger gains
(1 − y)F, and the two metabolite ledgers gain yF together. The original
parent observation still reports R, which already includes the precursor
of all formed metabolite. The derivative at M = 0 is yF ≥ 0. W and U are
nondecreasing. The parent retains its own boundary guarantees, and the
integrator remains responsible for keeping its trial and accepted states
within the model domain. y = 0 disables formation, y = 1 routes all parent
removal to formation, and k_m = 0 retains all formed metabolite in its
compartment. W and R represent cumulative amounts in one run with fixed
parameters.

The model holds the parent by value and statically reuses its Horae evaluator.
Projecting the unconverted amount from the existing total avoids a duplicate
integrated coordinate and preserves the six-state parent prefix. The
metabolite's unbound concentration uses the same native arithmetic and scaled
underflow path as the two parent concentrations. Aequitas owns the units,
Eunomia owns scalar arithmetic, and Horae owns stepping. The evaluator uses
fixed-size storage and leaves the caller's derivative untouched on errors.
A scalar cannot report a nonfinite concentration or metabolite elimination
flux. Native roundoff applies to a represented step and its ledgers.

The model parameters in the tests are assumed synthetic values. One fixed
yield and one first-order elimination rate describe a single circulating primary
metabolite. Organ-specific formation and compound calibration require separate
models and evidence. For a more general linear treatment of
parent and metabolite residence times after oral or intravenous input, see
[The primary metabolite kinetics model](https://pubmed.ncbi.nlm.nih.gov/3370305/).

## Reference calculation

The passive barrier is closed for the continuous reference. Start with
one mol in parent plasma and set both first-order elimination rates to one
per second and the yield to one half. Write p = exp(−t) when time is
measured in seconds. The active parent and metabolite amounts are p and
tp/2, respectively. The unconverted parent is (1 − p)/2, and eliminated
metabolite is (1 − p − tp)/2. With f_m/V_m = 1/4 m⁻³, metabolite AUC in
this fixture is W/4 in SI units.

For n = 16 steps of h = 1/16 s, use the polynomial
R(z) = 1 + z + z²/2 + z³/6 + z⁴/24. Applying it to the two-by-two Jordan
block for P and M gives P = R(−h)^n and M = R(−h)^(n−1) R'(−h)/2 at
t = 1 s. Use the linear ledgers to derive the other endpoint values.
The fixture uses exact rational arithmetic for this discrete reference
and an independent decimal exponential for the continuous reference.

The positive discrete map preserves the weighted amount ledger, which
bounds the sum of the raw amount coordinates by two per unit of input.
Exposure rows add at most another one half over the interval. The induced
one-norm of any power up to 16 is at most 5/2. The stage contract uses at
most three fused stage updates and four fused final updates per coordinate.
On the fixture's states, whose magnitudes are below two, bounding stage
perturbations with h times the matrix infinity norm at most 3/32 gives
at most 16 epsilons per active coordinate per step. Six changing
coordinates then give (240 × 16 + 2) epsilons including reference rounding.
The alternating Taylor bounds on R and R' at −h are h⁵/120 and h⁴/24,
respectively. Using them in the endpoint formula, the largest discrete to
continuous difference among the tested coordinates is below 5 × 10⁻⁷.

## Exposure and balance limits

Use fixed volumes and unbound fractions in each run. Start at 2 s with
(D, P, R, U_p, B, U_b, M, W, U_m) = (2, 8, 3, 5, 6, 7, 4, 2, 9)
in the state units above. The nonzero loss and exposure histories refer
to the same run and fixed yield. Their increments use the starting values
as offsets.

With zero absorption, exchange and clearance, amounts and both loss
ledgers remain constant. Each exposure increases by f_i A_i Δt / V_i
for its pool amount A_i. With positive free fractions the three rates
are 2, 3 and 1/2 mol/m³. With zero free fractions these rates vanish,
and passive clearance and competitive efflux transfer nothing even when
both are enabled. One step of 1 s and four steps of 1/4 s agree exactly
with those analytical expressions, including a replay that resumes from
the first checkpoint with a fresh Horae workspace.

For the routing limits, keep exchange and absorption zero, use a step
h = 1/4 s and parent first-order elimination rate k_e = 1/2 s⁻¹. For
metabolite first-order elimination rate k_m of 1/4 s⁻¹ or zero, write
a = 1 − h k_e = 7/8 and b = 1 − h k_m = 15/16 or 1. After n Euler
steps the parent amount is P₀ aⁿ. Summing the formed amounts weighted
by remaining clearance steps gives

    Mₙ = M₀ bⁿ + y h k_e P₀ (bⁿ − aⁿ) / (b − a).
    Rₙ − R₀ = P₀ − Pₙ.
    Wₙ − W₀ = M₀ + y (Rₙ − R₀) − Mₙ.

The ledger D + P + B + (1 − y)R + M + W is invariant. Plasma exposure
increases by (f_p/V_p)(Rₙ − R₀)/k_e. Brain exposure is linear because B
is constant. When k_m > 0, metabolite exposure increases by
(f_m/V_m)(Wₙ − W₀)/k_m. When k_m = 0, W is constant and the metabolite
exposure increment is h(f_m/V_m) times the sum of M_j over j = 0 to n − 1.
Verify yields 0, 1/2 and 1, with the no-clearance case using yield 1/2.
The nonnegative Euler factors and formation term give nonnegative
amounts, and the loss and AUC increments are nonnegative.

Over four steps the denominators of the oracle's dyadic intermediates and
Euler state updates divide 2¹⁷. The smallest possible term for the
exposure update uses a third-step amount with denominator 2¹² and the
increment factor h f_m/V_m = 1/32. The division by b − a is a power-of-two
rescaling. The magnitudes in the oracle and state updates are below 32,
so their integer significands fit within 22 bits. Equality therefore
uses no tolerance in binary32 or binary64.
