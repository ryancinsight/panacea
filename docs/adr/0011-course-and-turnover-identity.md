# ADR 0011: Preserve the input instant and catalytic turnover identity

Status: Accepted

## Scope

The 0.7 prerelease pharmacodynamics API exposes the same elapsed
schedule as the closed-form PK model. The published 0.6.0 API has
neither the exposure course nor the enzyme fit.

## Decision

Use a Horae input instant and borrowed Aequitas elapsed offsets. A raw
slice of instants would require subtraction during each pass, with the
same overflow and rounding checks on every trajectory. Offsets alone
lose the input event. Project once and store one extra scalar per course.
Compare origins before accepting even an identical slice. Match the
represented projection, without assuming recoverability of the original
points. The [clock contract](../response-course.md) covers collisions
and the common coordinate system.

Give catalytic turnover a distinct assay marker on Aequitas quantities.
A reciprocal-time alias alone unifies with frequency. The marker costs
no value storage and preserves the provider's concentration product.
[The kinetic contract](../enzyme-initial-rate.md) defines the enzyme
basis. Panacea originally used a local marker because adopting
[the provider type](https://github.com/ryancinsight/aequitas/pull/253)
would have required a second Aequitas package. Since [alpha.20](https://github.com/ryancinsight/panacea/pull/73),
[the enzyme fit](../../crates/panacea-core/src/enzyme/fit.rs) uses
[Aequitas’s `TurnoverRate`](https://github.com/ryancinsight/aequitas/blob/de63eec7f02ae98d1715521ac0fd8695d85d06d3/src/systems/si/quantities.rs#L249)
and `TurnoverRateSemantics` from the same package as enzyme concentration.

## Verification

Translate every instant and the origin by the same minute. The elapsed
predictions agree but scenario matching must reject the distinct inputs.
Test signed zero and adjacent origins on the same slice, cross-check the
enzyme rate against published parameters and reject frequency at compile
time for both the estimate and the uncertainty.
