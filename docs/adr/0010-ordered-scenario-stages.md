# ADR 0010: Ordered scenario stages

Status: Accepted

## Context

A decline witness depends on sample order within one scenario. Complete
scenarios are independent, but a delivery race can select a different
witness on ties or report a different first sample failure. Small windows
can cost less than a single scheduler admission.

## Decision

Keep [the portable fold](0009-incremental-response-reduction.md) as the
default. Enable Moirai's ordered stage policies through the optional
`stages` feature. The policy type selects placement at compile time.
The caller chooses the capacity and, for futures, the sample budget.
No policy selection uses a machine-specific timing threshold.

The [design and invariants](../window-decline.md#ordered-scenario-stages)
define the shared prefix, ordered reduction, work limits and ownership.
Use borrowed scoped jobs for blocking parallel work. Project the numerical
inputs lazily for futures. Only scheduler-owned tasks require a shared
owned clock. Resolve provenance on the caller. Keep Asclepius as the
response provider, Aequitas as the unit boundary and Eunomia as the
native scalar contract.

## Alternatives and consequences

Partitioning a single clock needs cross-partition peak statistics and
a proof for equal concentration vectors. Ordering by completion needs
a second ordering mechanism before reducing failures. Cloning complete
input records would retain assay evidence in every worker. Ordered paths
avoid these costs but can wait behind a slow earlier path.

Qualify each policy against the exhaustive oracle and the portable query,
including signed clocks, path-major errors and ties. Check suspension,
drop, restart and thread transfer separately. Measure allocation and
latency at several window lengths. Leave the portable query available
for deployments without scheduler support.
