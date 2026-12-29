# ADR 0008: Typed compartment balances

Status: Accepted

## Decision

Panacea owns the fixed-volume pharmacokinetic compartment model. Aequitas
provides volume and volumetric clearance quantities. Eunomia provides native
scalar operations. Horae owns explicit time integration and defines the
generic system interface. A local reaction system, such as Prometheus,
computes each compartment's stoichiometric production rate.

The model borrows immutable topology, uses a common positional species order,
and presents a compartment-major concentration state in SI units to Horae.
For species $s$ in compartment $i$, write $C_{i,s}$ for concentration
and $V_i$ for volume. A directed transfer with clearance $Q$ produces
amount flux $F = Q C_{i,s}$. The source concentration derivative receives
$-F/V_i$. A receiving compartment $j$ receives $+F/V_j$. An external
destination contributes only the source loss. Local reaction production is
already a concentration derivative in mol/(m³·s).

Summing $V_i\,dC_{i,s}/dt$ across compartments cancels every internal
flux in exact arithmetic. External loss decreases the total by that flux.
Applying the same species weights to each volume-weighted reaction rate
preserves any invariant shared by the local stoichiometric networks. The
caller supplies the same species ordering in each network and transfer.

### Transport positivity

With nonnegative concentrations and clearances, an empty compartment loses
no solute and receives only nonnegative flux, so its transport derivative
is nonnegative. At a forward Euler step of length $h$, each donor retains
the fraction $1-h\sum_j Q_{ij}/V_i$, including clearance to the external
sink in the sum for each species. Incoming terms have nonnegative weights.
For transport alone this gives a sufficient step condition
$h\sum_j Q_{ij}/V_i \le 1$ in exact arithmetic. Local reactions and other
integration methods need their own positivity conditions.

## Representation and dispatch

Amount state would require volume conversions before and after each
Prometheus evaluation. Concentration state lets the provider borrow the
input block and fill the caller's derivative block directly. The
`CompartmentSystem<T, R>` implementation specializes over the Eunomia
scalar and Horae reaction system. The default reaction type represents
transport-only topology. The topology and workspaces belong to the caller.
Derivative evaluation uses scalar temporaries and allocates no storage.

The model stores the topology slices and the species stride. Construction
checks the product of the stride and compartment count before evaluation
uses it as the state length. Validation checks complete eight-value blocks,
then locates the first invalid value in the earliest failing block or tail.
The shared generic validator specializes separately for each scalar and
predicate. This bounds extra validation for an early failure to one block.
The receiving state index stays paired with its volume and resulting rate
through either transport calculation.

Optional destination indices use a transparent nonzero encoding to fit one
machine word. Configuration validates endpoint indices and quantities before
evaluation. Invalid state length or concentrations preserve the supplied
derivative. A provider or arithmetic failure during evaluation may leave a
partial derivative. The caller receives a contextual error and can discard
that buffer. The evaluator accumulates in the selected scalar precision.
An overflow in an individual rate or partial sum can produce an error
even when the exact net derivative is finite.

The direct path computes one flux and divides by the applicable volumes.
When the intermediate flux is subnormal or overflows, native binary
normalization keeps positive IEEE significands in the half-open interval
$[1,2)$. Multiplication
and division of those significands stay in a finite, well-scaled range before
the combined power of two is applied. The shared normalization also serves
the analytical one-compartment solver.

## Verification and distribution

The non-publishable `panacea-compartment-verification` consumer binds the
model to the Prometheus reaction network. Its two-volume tracer converts
one solute into another and transfers the first solute to the second volume.
The independent closed form checks trajectory, positivity, volume-weighted
conservation and the native scalar modes. Horae owns the stepper and its
workspace. Core tests cover external clearance, shape and input errors,
smallest positive concentrations, and overflowed intermediate fluxes.

The conservation and positivity tests use an integer amount-flux matrix
as an independent oracle. Row totals subtract departures, column totals
credit arrivals, and the external column defines the total loss. Each
volume is a power of two. A flux is at most 128 mol/s. Each compartment has
two arrivals, two internal departures, and at most one external departure,
so its amount-rate magnitude is at most 640 mol/s per species. The sum
across three compartments is bounded by 1,920 mol/s. With volumes at most
eight m³, the common denominator of any concentration-rate sum is at most eight.
These bounded integers and dyadic values are exactly representable in
binary32 and binary64. The suite also checks the adjacent representable
clearances around zero and the adjacent Horae forward Euler steps around
the exactly representable one-second positivity limit for one transfer.

The [core manifest](../../crates/panacea-core/Cargo.toml) enables
`horae-time` for `compartment-pk`. Only the
[verification manifest](../../verification/compartment-pk/Cargo.toml)
declares `prometheus-kinetics`, as a dev-dependency with `std` enabled.
The [coupled tracer](../../verification/compartment-pk/tests/compartment_pk.rs)
uses that network without adding Prometheus to the published core graph.

The [lockfile](../../Cargo.lock) resolves both packages from crates.io.
The corresponding sources are the
[`horae-time` 0.10.2 `ExplicitSystem` contract](https://github.com/ryancinsight/horae/blob/d2ae285bc8dd7383ef90a331ed093ac733edf248/src/system/explicit.rs#L10)
and the [`prometheus-kinetics` 0.5.0 `ReactionNetwork`](https://github.com/ryancinsight/prometheus/blob/d929bd518aa417727b61e9a75eca034e073333e2/src/network.rs#L221).
