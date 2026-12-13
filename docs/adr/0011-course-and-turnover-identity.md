# ADR 0011: Preserve the input instant and catalytic turnover identity

Status: Accepted

## Scope

The unreleased 0.7 pharmacodynamics surface exposes the same elapsed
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
basis. Adopting [Aequitas's named type](https://github.com/ryancinsight/aequitas/pull/253)
requires a compatible registry cohort for the other assay quantities.
An extra copy of Aequitas for this field alone would prevent typed
multiplication by the current enzyme concentration.

## Verification

Translate every instant and the origin by the same minute. The elapsed
predictions agree but scenario matching must reject the distinct inputs.
Test signed zero and adjacent origins on the same slice, cross-check the
enzyme rate against published parameters and reject frequency at compile
time for both the estimate and the uncertainty.
