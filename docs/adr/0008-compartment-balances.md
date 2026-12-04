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
model to the real pinned Prometheus network. Its two-volume tracer converts
one solute into another and transfers the first solute to the second volume.
The independent closed form checks trajectory, positivity, volume-weighted
conservation and the native scalar modes. Horae owns the stepper and its
workspace. Core tests cover external clearance, shape and input errors,
smallest positive concentrations, and overflowed intermediate fluxes.

The published core depends on the registry Horae interface. The verification
consumer owns the exact Prometheus source pin while its crate is unavailable
on crates.io. Once the provider publishes, its registry integration can be
qualified independently of Panacea's package graph.

See the [Horae system contract](https://docs.rs/horae-time/0.4.0/horae/system/trait.ExplicitSystem.html)
and the [pinned Prometheus network](https://github.com/ryancinsight/prometheus/blob/90cf0e72bf3e0bc490f99e46a110fd1b8b4c4978/src/network.rs).
