# Maximum decline in a scheduled window

## Contract

Given validated fixed fits and named PK alternatives, call
`set.maximum_decline(first, last)` or use the same method on a single
trajectory. Both schedule indices are inclusive. Require first < last
and both indices in range. Evaluate every selected sample of every
participating path, including interior offsets. A failed sample keeps
its original index, elapsed duration, agent, scenario and cause. Failures
outside the selected window do not affect the query.

For a response p at a represented concentration vector c, define

    D = max over s, first ≤ i < j ≤ last of max(0, p(s,i) − p(s,j)).

This measures an absolute drop in predicted kill fraction at two scheduled
assay readouts. It makes no claim about a continuous-time maximum, a
relative change, cumulative effects or probabilities over scenarios.

Return the native maximum, its scenario ID, indices and elapsed offsets.
For ties prefer the first declared scenario, then the earliest destination,
then the earliest highest native response strictly before that destination.
The first pair witnesses a zero maximum. A higher peak can produce the
same rounded difference as a lower peak. Only the native witness has
this tie rule. The bounds enclose the maximum itself and may come from
other pairs or other scenarios.

## Streaming proof

Use the [paired arithmetic](paired-change.md) at the represented
concentrations. For unequal inputs a pair contributes
[max(0,Lᵢ−Uⱼ), max(0,Uᵢ−Lⱼ)] with outward subtraction. Identical
inputs to fixed fits give exactly zero. Taking a maximum separately on
each side encloses the maximum of all admitted drops.

Just before j, keep the native peak and its index, the greatest L,
and the greatest U among prior samples. Monotonicity of rounded
subtraction makes each prefix maximum sufficient for its corresponding
difference. Equal inputs already yield zero after clamping the native
and lower differences. For the upper bound also keep the greatest U
from a vector different from the upper leader's vector. Use it when
the current vector matches the leader, or contribute zero if absent.
A new distinct leader demotes the previous leader. Any other distinct
vector can only raise the secondary maximum. Repeated vectors have
identical enclosures. This preserves both maxima by induction.

Evaluate before updating the prefixes to exclude self-pairs. Reset them
for every scenario. Compare completed results by maximum, preserving
the witness only for a strictly better native value. Combining pointwise
extremes could splice unrelated scenarios. Checking only endpoints
misses rounding plateaus and interior enclosure extrema. Exhaustive
pairs provide a test reference but cost quadratic time.

After validation the scan costs O(S W N) for S scenarios, W scheduled
samples and N agents. It uses O(N) stack storage and no heap or history.

## Independent verification

The [integer oracle](../crates/panacea-response/tests/paired_change/decline.rs)
enumerates every strict pair in all six windows of four offsets. Seed
0xEC500012 generates 256 sets of three two-agent scenarios in each of
binary32 and binary64. Use the [integer survival counts](paired-change.md)
to form each drop as a rational number and compare maxima by cross
multiplication. The comparison products are bounded by 160000² in i64.
Only the winning numerator and denominator enter floating point. Both
are exactly representable. Test containment by fused residual signs
without tolerance. The maximum, including clamping against zero, is
1-Lipschitz in the sup norm. Thus the paired accuracy budgets of 64ε
for native values and 128ε for bounds carry over without a window factor.

Separately enumerate the public paired API in reverse subtraction order
to check equality of both bounds. Compare native witnesses with an
exhaustive scan of the public sample values. The crossing fixture gives
a drop of 124/225 on the fast trajectory. The steady trajectory is flat.
Adjacent offsets at ε repeat a represented input, while the interior
sample at ε between zero and 2ε gives a larger upper bound than the
endpoint pair. Saturation tests separate the native winner from the
scenario with the greatest upper bound and enforce the earliest peak.
A late underflow must retain the first failing index in the window.

```sh
cargo test --locked -p panacea-response --test paired_change --test scenarios
```

## Moirai integration

Panacea owns the prefix invariant, evidence and response arithmetic.
Moirai owns ordered traversal and suspension. The synchronous fold
enumerates a validated slice per path, adding its first index back to
each position. Only the cooperative fold needs a per-sample boundary
check because its budget can span paths. Both use the same observation
transition. Reduce one completed prefix into the global witness before
starting the next one. This prevents a drop across scenarios.
The cooperative view yields after a positive budget of successful samples
across paths, including an exact final multiple. Errors stop immediately.
Dropping the future releases its state. No jobs, queues or histories persist.

A fold over whole trajectories could monopolize the caller on long paths.
An unordered map could change the witness. Both are excluded. Compare both
drivers against exhaustive pairs and check poll counts at path boundaries.

For N agents the only retained concentration vector has N entries. The
secondary peak uses zero as the identity of the nonnegative maximum.
When it is at most the destination lower bound, the upper contribution
is zero. This also preserves positive zero on a repeated control.

For precision p, maximum exponent E and least subnormal q,
4 epsilon / MAX equals q / (1 − 2⁻ᵖ). It rounds to q under nearest
rounding with gradual underflow. The radius terms 2q and 8q are exact.
The tests compare all three spacings to their native bit patterns.

Run `cargo bench --locked -p panacea-response --bench decline` for direct
and cooperative cost per (scenario, offset) on the same validated inputs.
The benchmark polls the always-ready source with a budget of 64. This
excludes external executor scheduling and setup. See the
[response audit](response-audit.md) for the paired baseline comparison.

## Ordered scenario stages

Enable `panacea-response/stages` to choose an ordered Moirai policy.
For a validated set, inclusive indices `first < last`, nonzero path limit
`k` and nonzero sample count `budget`, use these calls.

| Policy from `panacea_response::stages` | Query | Execution |
| --- | --- | --- |
| `Inline` | `set.staged(Inline, k).maximum_decline(first, last)` | Lazy caller iterator |
| `Scoped(SyncTask)` | `set.staged(Scoped(SyncTask), k).maximum_decline(first, last)` | Borrowed, joined worker jobs |
| `Local` | `set.staged(Local, k).maximum_decline(first, last, budget).await` | Caller polls concurrent paths |
| `Scheduled` | `set.staged(Scheduled, k).maximum_decline(first, last, budget).await` | Workers poll owned futures |

Each policy validates the window before dispatch. Each path uses the same
ordered prefix and agent combination. Let D, L, U be its native maximum
and its two outward endpoints. Combining two consecutive groups takes
the componentwise maxima of D, L and U and retains the left witness on
a tie in D. This is associative because the result is the first attaining
witness in the concatenation. The ordered stage also makes the first
delivered domain error the first failing scenario in input order.
`StageError::Item` preserves the original domain error. Worker admission
errors remain separate under `StageError::Executor`.

The two async policies project only validated numerical parameters per
admitted path. Every complete budget yields **within that path**. Several
paths can advance in one caller poll. Use `cooperative` for a global poll
limit. Dropping the local query releases its state. Dropping a scheduled
query requests cancellation and an active poll can still finish.

For S scenarios, W requested offsets and N agents, the work is O(S W N).
The inline fold retains O(N) state. Other stages admit at most min(k, S)
paths including completed results waiting for delivery. Their retained
path state is O(min(k, S) N). The scheduled policy also copies W − 1
offsets into one shared allocation. Equal, nonnegative strictly increasing
clocks can differ in zero sign only at the initial instant. Keep the first
selected time from each path, share the rest, and resolve the witness
against the original row. No policy stores response histories.

Run `cargo bench --locked -p panacea-response --all-features --bench decline`
for all six queries. Each timed policy first checks the portable answer.
See the [paired comparison](response-audit.md) for measured trade-offs.
