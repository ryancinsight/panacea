# Unbound brain exposure and competitive barrier efflux

The six Horae coordinates are depot, plasma and eliminated amount (mol),
unbound plasma exposure (mol·s/m³), brain amount (mol), and unbound brain
exposure (mol·s/m³). The first four keep the oral model's state order. The
brain and plasma are well-mixed fixed volumes with constant free fractions
in [0, 1]. Their unbound concentrations are C_p = f_p P/V_p and C_b = f_b B/V_b.
Both AUC derivatives are their corresponding unbound concentrations. Aequitas
owns quantities, Eunomia owns scalar arithmetic, and Horae owns stepping.

With volumetric permeability PS, efflux capacity Q (mol/s), tracer
half-saturation K_m, competitor affinity K_i, and fixed unbound competitor I
at the efflux site, the net plasma-to-brain transfer is

    J = PS (C_p − C_b) − Q C_b / (C_b + K_m (1 + I/K_i)).

Competing occupancies have equilibrium weights 1, C_b/K_m and I/K_i.
Normalizing the tracer weight gives the efflux fraction. The model uses
nonnegative PS, Q and I, with positive finite K_m and K_i. PS = 0 removes
passive transfer, Q = 0 removes efflux, and I = 0 gives the ordinary saturable
efflux law. Increasing I decreases efflux at fixed C_b. The competitor is
an externally specified condition and carries no tracer amount. For the
distinction between rate and extent of unbound brain delivery, see
[Hammarlund-Udenaes et al., *On the Rate and Extent of Drug Delivery to the Brain*](https://pubmed.ncbi.nlm.nih.gov/18058202/).

The oral model supplies absorption and elimination through its existing static
Horae implementation. Keeping the original four-state model as a component
allows plasma-only callers to keep their state layout and preserves one
implementation of both oral rates. Posting −J to plasma and
+J to brain gives d(D + P + E + B)/dt = 0 in exact arithmetic. At an empty brain
J ≥ 0, at empty plasma J ≤ 0 and elimination vanishes, and the oral depot and
elimination boundaries retain their existing signs. This is an inward-pointing
continuous system. A numerical step must still respect the integrator's step
constraints. The derivative is written only after input coordinates and output
range checks pass.

Scaled barrier terms store a native significand and an integral power of two.
Products and quotients of normalized significands stay in [1/2, 4). Sums and
differences align powers of two before arithmetic. This keeps a recoverable
flux when the reported unbound concentration rounds to zero or the raw
competitor ratio overflows. Concentrations used for reporting and AUC must
themselves be representable in the selected scalar. Arithmetic rounds at each
native operation, so a near-cancellation is governed by the absolute error
of its terms. The implementation does not claim correctly rounded net flux
for arbitrary inputs. There are no per-evaluation heap allocations.

For the passive-only reference fixture, PS f_p/V_p = PS f_b/V_b = 1/s and
P(0) = 1 mol. With time measured in seconds, B = (1 − e^(−2t))/2 and P = 1 − B.
The brain AUC equals (t − B)/4, while the plasma AUC equals t/2 minus brain AUC.
The invariant relating AUC and B also holds under RK4. Replace e^(−2) with
R(−1/8)^16 for its exact discrete endpoint, where R is the fourth-order Taylor
polynomial of the exponential.

For this fixture the RK4 matrix has nonnegative amount and AUC entries.
Amount columns sum to one before the AUC entries, which add at most h/2 to
a column. Its induced one-norm is therefore at most 1 + h/2, and over 16
steps it stays below two. The four changing coordinates stay below two in
magnitude on all stages. Each component receives at most three fused stage
updates and four fused final updates. Concentration scales in this fixture
are dyadic and the transport gradient needs one rounded subtraction. With
the stage factors summing to at most one and the infinity norm of the scaled
linear matrix at most 2h = 1/8, bounding the errors successively through
the stages gives at most 16 machine epsilons per coordinate and step. The
test allows (128 × 16 + 2) epsilons after propagation and reference rounding.
For x = 1/8, the alternating series bounds R(−x) − exp(−x) by
x⁵/5! − x⁶/6! + x⁷/7!. Multiplying by 8R(−x)¹⁵ bounds the largest
continuous-to-discrete amount difference below 3.1 × 10⁻⁷.

The reference fixture uses one oral tracer
with synthetic quantities. It supplies no compound-specific parameters,
clinical prediction, metabolite accounting, or physiological calibration.
