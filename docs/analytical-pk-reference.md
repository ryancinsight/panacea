# Analytical PK reference

This example follows an abstract tracer in a single well-mixed compartment of constant volume after an instantaneous input, with only first-order elimination. It has no active drug, disease calibration, dosing recommendations, or efficacy claims.

With initial amount A₀, volume V and nonnegative elimination rate k, separation of dA/dt = −kA gives A(t) = A₀ exp(−kt). The concentration is A(t)/V, and the eliminated amount is A₀ − A(t). Both amounts are nonnegative and their sum is A₀ up to rounding. The implementation uses Aequitas SI quantities and Eunomia scalar operations. Tests cover both native precisions, conservation, tiny time, zero elimination, invalid input and examples of underflow in intermediate calculations. Extreme finite and subnormal values still have floating-point rounding limits.

Run `cargo run -p panacea-core --example one_compartment`. The dimensionally typed example reports 2.000, 1.000 and 0.500 mol/m³ at zero, one and two seconds. Exposure integrals, multiple compartments, reference dataset calibration, and independent qualification are follow-up milestones, not claims of this change.
