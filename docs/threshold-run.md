# Longest threshold-exceeding readout run

`longest_run_at_or_above` bounds the longest consecutive run of scheduled
readouts at or above a declared response threshold `theta` within each named
scenario over an inclusive window `[first, last]`.

## Contract

- The threshold `theta` is a finite dimensionless fraction in `[0, 1]`.
- Unlike pairwise decline, a single-point window `first == last` is valid.
- For each scheduled readout `k` in `first..=last`, the model evaluates the
  native fraction killed `p_k` and its outward interval `[lower_k, upper_k]`.
- Three consecutive-run lengths are tracked independently inside each path:
  - `len`: longest consecutive run with `p_k >= theta` (native prediction).
  - `lower_len`: longest consecutive run with `lower_k >= theta` (guaranteed).
  - `upper_len`: longest consecutive run with `upper_k >= theta` (possible).
- At represented inputs, `lower_len <= len <= upper_len` holds for every path
  and after taking the maximum across scenarios.

## Tie-breaking and diagnostics

- Within one scenario, the earliest run attaining `len` is reported.
- Across scenarios, the first scenario attaining the maximum `len` wins.
- `lower_len` and `upper_len` are aggregated independently across all scenarios,
  so another scenario may witness either bound.
- When `len == 0`, both `indices` and `offsets` are `None`.
- Validation checks `threshold` before window indices, then `first > last`,
  then evaluates samples in delivery order and reports the first sample error.
