# Time-indexed exposure and response

## Contract

Each entry in `ExposureCourse::times` is a duration from one common
input, never a step size or wall-clock timestamp. For Horae instants
subtract the same input instant before supplying offsets. Storing an
instant and explicit origin could enforce point versus duration typing
but would change existing callers and still require a shared origin.
The closed-form evaluator consumes elapsed durations directly. New
[paired inputs](paired-change.md) name these values `offsets`.
One fixed-volume tracer and one fixed direct fit describe each agent.
For elapsed t the concentration is A₀ exp(−kt)/V. Evaluate the direct
response at that concentration on the original assay basis. For multiple
agents, combine the same-time predictions under [Bliss independence](bliss-response.md).
Each sample represents a separate population on the same assay protocol.
The clock selects the exposure. It does not change assay incubation time.
Repeated samples neither accumulate cell loss nor imply recovery,
feedback, delayed effects or a joint confidence level.

## Design

Use the [analytical PK model](analytical-pk-reference.md) at absolute
elapsed times. Recursively advancing concentrations would make predictions
depend on intervening samples and could accumulate rounding error.
A nonempty, strictly increasing sequence of finite nonnegative Aequitas
times can start after zero. Reject duplicate represented times, including
a conversion tie. Check the entire clock and all source, agent and assay
links before returning a course. The caller establishes that the modeled
concentration is the relevant functional exposure, that all tracers share
the input origin and that the independence assumption is appropriate.

Borrow the schedule, tracer evidence and fixed models. Stream indexed
samples in native precision. One tracer yields its direct prediction.
For multiple tracers, fold the same pinned Asclepius independent response
used by [joint intervals](joint-exposure.md) in agent order. One sample
uses O(N) storage for N monotherapies, independent of schedule length.
Do not materialize an agents-by-times matrix or retain solver history.

Each sample is independently fallible. Report its time, index and agent
on failure. Never return a partial combination. For finite t and k and
positive V, concentration is strictly positive if and only if the input
amount is positive. Treat a rounded zero in that case as unresolved,
even if a different agent saturates. An actual zero input is a valid
control. A later representable sample remains usable after an overflow.
The direct model takes represented concentrations as inputs. The course
does not propagate PK rounding or parameter uncertainty into an interval.
For a finite set of paired PK alternatives, use
[matched exposure scenarios](matched-scenarios.md).

## Verification

The [public API tests](../crates/panacea-response/tests/course.rs) use
`ResponseCourse::new(&models, &exposure)` and iterate over `course.samples()`.
They use the IEEE and elementary-function accuracy assumptions of the
[direct interval analysis](bounded-exposure.md) and the analytical PK
reference. The error budgets below apply to the specified fixtures only.

### Single tracer

Replay the [MoBi liver A capture](mobi-reference.md) at all 21 times,
0 through 300 minutes. Check concentration against the exported µmol/L
column using its one binary32 epsilon export allowance plus eight native
epsilons for PK and conversion. The separate synthetic assay assumes
a midpoint of 1 µmol/L, slope 2 and maximum 3/4. For exported x in
µmol/L, evaluate the rational reference 3x²/(4+4x²) directly. MoBi
supplies only the exposure trajectory.

The response derivative with respect to log concentration is bounded
by mh/4 = 3/8. Thus half a binary32 epsilon covers export error in the
response. Allow 16 native epsilons in addition. The PK error and midpoint
conversion contribute less than four, the direct law less than seven
on this grid (use the upper bound 6εz on argument error with logistic
derivative at most m exp(−z), and 4εm for evaluation). The reference
products, addition, division and conversion fit within the remaining five.

### Matched pair

For i from 0 to 5 use t = 2i seconds and d = 4^i. With a common binary
scale u, initial concentrations 4u, 4u, elimination rates ln 2, (ln 2)/2
per second, midpoints u, 2u, slopes 1, 2 and ceilings 3/4, 1/2, the
concentrations in midpoint units are 4/d and 2/√d. The two killed counts
are 3 and 2 out of n = d + 4. Counting disjoint outcomes gives
3(n−2) + 2(n−3) + 6 = 5n−6 killed pairs out of n². All counts fit
exactly in both precisions. Use 256 schedules from seed 0xEC500009,
scale exponents −96 through 96 and replay in both directions.

All outputs here are normal. Use a relative limit of 64 native epsilons.
Rate representation contributes at most 3.5ε in the decay argument
(t ≤ 10). The compensated product, native exponential and exact binary
scales keep concentration error below 8ε. The slope is at most two,
so the log odds change by less than 17ε. The direct law contributes less
than 39ε relative error because the absolute log odds stay below 5.55
and the relative sensitivity to that argument is at most one. For union
P = a+b−ab, the sum of the relative sensitivities is (P−ab)/P ≤ 1.
The pairwise FMA, rounded reference division and higher-order terms
fit within the remaining 8ε. A separate three-tracer test checks exact
agreement with singleton joint domains at adjacent represented times.

```sh
cargo test --locked -p panacea-core --features pharmacodynamics --test exposure_course --test mobi_reference
cargo test --locked -p panacea-response --test course
```
