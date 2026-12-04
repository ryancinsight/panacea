# ADR 0005: Structured assay context

Status: Accepted

## Decision

Panacea 0.2.0 replaces the free-text `Affinity::assay` field with
`AssayContext<'a, T>`. A context carries a reported method, a protocol
identifier or description, or both. A free-text legacy assay maps to the
protocol field when the method cannot be recovered. An entirely absent
context or a supplied blank field produces a validation error.

Aequitas owns the temperature, concentration, duration and electric
potential quantities. Eunomia owns the scalar contract. Panacea owns the
reported evidence and its domain validation. It borrows reagent slices to
represent multiple experimental reagents and their source order. A reported
reagent may have an unknown concentration. A zero concentration is an
explicit value. Missing conditions have no imputed defaults.

Represent target and expression host separately. Record conformation and
kinetic inhibition mode independently of the binding-site relationship.
An allosteric binding report supplies no kinetic classification by itself.
Store membrane potential in the intracellular-minus-extracellular
convention. Callers must resolve any source sign convention before reporting
a value.

## Invariants and verification

Validate finiteness before comparing a supplied number with zero. Accept
absolute temperature, duration and reagent concentrations in the finite
nonnegative part of the native scalar domain. Accept either sign for
potential. The affinity endpoint remains finite and strictly positive.
pH is the negative base-10 logarithm of dimensionless hydrogen-ion activity.
Positive activities below, at and above one give positive, zero and negative
pH respectively. A finite reported pH requires no artificial 0–14 clamp.
The constructor returns the same native scalar bits for valid input.
See the [IUPAC definition](https://goldbook.iupac.org/terms/view/P04524).

An absent quantity contributes no predicate. A supplied reagent slice is
valid exactly when every supplied concentration satisfies its domain. The
validator returns the first failed field, including the zero-based
index for a reagent failure. It performs a single pass over each slice
without allocation or widening.

The integration tests construct observations through the public API.
They verify Celsius and micromolar conversion against their definitions,
independent assay and target attributes, blank versus missing provenance,
signed zero and its adjacent representable values, and nonfinite rejection
in both native precisions. The pH property test uses IEEE exponent bits as
an independent classification oracle.

## Alternatives and limits

A string alone preserves source wording but cannot distinguish typed
conditions. Making all fields required would force invented metadata.
A discriminated kinetic-and-binding-site enum would conflate two independent
observations. The structured context preserves source wording while
validating only the fields represented by this contract.

The contract checks representation and value domains. Registry membership,
assay comparability, kinetic inference, uncertainty and evidence ingestion
have separate acceptance criteria. An empty reagent list conveys the absence
of reported entries and cannot establish experimental absence.
