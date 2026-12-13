# Enzyme initial-rate kinetics

Panacea evaluates the single-substrate Michaelis–Menten initial rate at the
conditions of a qualified turnover fit. The fit borrows a positive point
$K_m$ from an enzyme-activity assay and records a nonnegative $k_{\mathrm{cat}}$
as inverse seconds on an explicit enzyme concentration basis. Both
parameters share the source, target, substrate and assay. The caller
supplies free substrate and catalytically available enzyme concentrations on
the stated basis, in mol/m³. The output is the initial substrate turnover
rate in mol/(m³·s). The model validates the fit once and borrows it without
allocation.

For substrate $S \ge 0$, enzyme $E \ge 0$, and $K_m > 0$, the initial rate is

$$
v_0(S,E) = E\,k_{\mathrm{cat}}\frac{S}{K_m+S}.
$$

The exact model gives $0 \le v_0 \le E k_{\mathrm{cat}}$, half the limiting
rate at $S=K_m$, and a linear response to $E$. Scaling the significands
and binary exponents separately keeps the saturable turnover and its
product with $E$ out of the scalar's intermediate underflow and overflow
range. The native saturation kernel is shared with transport and brain
efflux. Each multiplication, addition and division uses the selected
Eunomia scalar. Aequitas supplies the rate's physical dimensions. The
result becomes a native scalar after multiplication by $E$. A final
overflow returns an explicit error. Underflow follows native rounding.
For binary64, each normalized input exponent lies between −1074 and 1023.
A fixed number of sums and differences of these exponents and the
significand normalization shifts fit in a signed 32-bit exponent.
The shared bounded evaluation caps rounding overshoot at the limiting
turnover before the enzyme multiplication. Applying that cap before
materialization gives transporter uptake the same result as a cap at its
native capacity after materialization, by monotonic rounding.

The model rejects censored endpoints, other assay methods, an explicit
inhibition mode or inhibitor list, mismatched substrate identity and
invalid numeric inputs. The caller identifies a single-substrate fit and
uses the assay conditions and enzyme basis from its provenance. The
scope is initial rates for that assay. It excludes depletion, product
feedback, reaction integration and time-dependent inhibition.

Use `TurnoverRate::from_base` with turnovers per second on that basis
for the estimate and uncertainty. Its Aequitas dimension carries the
assay marker independently of cycle frequency. Multiplying by enzyme
molarity adds exponents to give mol/(m³·s). Do not pass a sampling rate.

## Published turnover reference

[Aertgeerts et al. (2004), Table 1B and the enzyme kinetics
methods](https://doi.org/10.1110/ps.03352504) report $K_m=138$ µmol/L,
$k_{\mathrm{cat}}=24$ s⁻¹, and $k_{\mathrm{cat}}/K_m=1.7\times10^5$
L/(mol·s) for the wild-type extracellular domain of human DPP4 expressed
in Hi5 cells, using Gly-Pro-pNA. The colorimetric assay used 1 nmol/L
enzyme, substrate concentrations of 15–2000 µmol/L and a buffer at pH 7.4.
The replay uses the reported enzyme concentration basis. Table 1B gives
point estimates for this row. The target is
[human DPP4, UniProt P27487](https://www.uniprot.org/uniprotkb/P27487/entry)
and the expression host is
[Hi5, derived from *Trichoplusia ni*](https://www.ncbi.nlm.nih.gov/bioproject/308418).
The substrate identifier refers to the
[Gly-Pro-pNA parent compound](https://pubchem.ncbi.nlm.nih.gov/compound/4297684).

For the reported enzyme concentration, substrate concentrations of 46,
138, 414 and 1242 µmol/L give 6, 12, 18 and 21.6 nmol/(L·s) from the
tabulated fit. These are analytical predictions within the assay's
substrate range. The test also recovers catalytic efficiency from a rate
and checks it against the table's rounded efficiency. The qualification
covers initial-rate predictions from the fit values.

The integer corpus keeps all integer products and sums exactly
representable in both scalar formats. Its three-machine-epsilon relative
bound covers the rounded quotient, the rounded enzyme multiplication and
the reference division. The DPP4 replay uses an eight-machine-epsilon
relative bound to include unit conversion and reference rounding.

The following command runs the published reference, exact boundary cases
and seeded integer ratios.

    cargo test --locked -p panacea-core --test enzyme_initial_rate
