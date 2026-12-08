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
converted and unconverted parent. With metabolite elimination frequency k_m,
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
yield and one elimination frequency describe a single circulating primary
metabolite. Organ-specific formation and compound calibration require separate
models and evidence. For a more general linear treatment of
parent and metabolite residence times after oral or intravenous input, see
[The primary metabolite kinetics model](https://pubmed.ncbi.nlm.nih.gov/3370305/).

## Reference calculation

The passive barrier is closed for the continuous reference. Start with
one mol in parent plasma and set both elimination frequencies to one
inverse second and the yield to one half. Write p = exp(−t) when time is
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
