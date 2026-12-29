# ADR 0009: Incremental response reduction

Status: Accepted

## Context

The maximum decline depends on observation order and identity. Complete
scenario histories cost O(S W) records. Scheduling a whole path as one task
does not bound the work on a single poll when the schedule grows.

## Decision

Panacea owns the reduction state, admissible schedule, native witness and
outward bounds. Use the portable Moirai fold for both direct and cooperative
evaluation. The latter adapts an iterator with futures-util without default
features. Apply one transition per observation in declaration order, then
in increasing time order within a scenario. A completed path contributes
one candidate. Discard its prefix before starting the next path.

The [response adapter](../../crates/panacea-response/Cargo.toml) uses
`moirai-stream` from crates.io for both paths. Only the optional
[ordered stages](0010-ordered-scenario-stages.md) require `moirai-iter`.
Neither dependency enters `panacea-core`. Asclepius owns the response law,
Eunomia the scalar operations and Aequitas the units.

## Consequences

A budget limits completed samples between yields. It does not bound elapsed
time per sample. Failure preserves the first failing input. Cancellation
drops the unfinished reduction. No task or buffer outlives the caller.
Unordered delivery could change witnesses or mix exposures across paths.
Parallel precomputation would require restoring order before reduction.

See the [proof and qualification](../window-decline.md) for the independent
rational comparison, exact driver parity and work budget tests.
