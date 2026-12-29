# ADR 0012: Distinguish first-order PK rate constants from frequency

Status: Accepted

## Scope

Panacea 0.7.0-alpha.19 adopted Aequitas 0.11 for typed absorption and
elimination constants ([aequitas#259](https://github.com/ryancinsight/aequitas/issues/259)).
The [locked Aequitas release](../direct-response.md#response-dependencies)
defines [`FirstOrderRateConstant`](https://github.com/ryancinsight/aequitas/blob/c14b4f16a1e946a26fc02bd5f4cc7fc6481c9223/src/systems/si/quantities.rs#L252)
separately from `Frequency` and nuclear `DecayConstant`.

## Decision

Store every first-order pharmacokinetic rate as
`FirstOrderRateConstant<T>`. The coherent value remains s⁻¹, so the
existing scalar solvers are unchanged. Callers convert min⁻¹ and h⁻¹
with `PerMinute` and `PerHour`, and a half-life with `from_half_life`.

`OralExposure::new` takes `OralRates { absorption, elimination }`.
The two constants share one dimension. Named fields record which
constant is absorption and which is elimination.
`OneCompartment` and `MetaboliteAccounting` each take a single
elimination constant.

No local reciprocal-time type is introduced. A frequency does not
convert into this quantity. A nuclear decay constant converts only
through `FirstOrderRateConstant::from_decay_constant`.

## Verification

`from_half_life` of one second equals the previous `ln 2` base value
in both native precisions, and the one-compartment states agree at
zero, one and two seconds. `PerMinute` of the MoBi rate `0.01` equals
the previous `Quotient<One, Minute>` base value, and the compartment
states agree. Exchanging the named oral fields changes the elimination
ledger. Frequency, kilohertz and `DecayConstant` fail to type-check.
