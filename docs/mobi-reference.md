# MoBi reference interoperability

The [Open Systems Pharmacology fixture](https://github.com/Open-Systems-Pharmacology/OSPSuite-R/blob/7482b90e043fcbb47048484b2c35ad250a849830/inst/extdata/simple.pkml)
is a synthetic MoBi model originating in MoBi 8.0. The reference capture
loads that file through OSPSuite Core 12.3.32 and runs SimModel 4.0.0.75
with CVODES, using the official ospsuite 12.4.5 Apple Silicon archive.
The capture retains the model's equations, initial conditions and sample
schedule. It adds the two existing A concentration outputs and tightens
the CVODES tolerances. The source model contains no measured values used
by this comparison or biological species assigned to the abstract tracers.

## Mapping and acceptance

Reaction R1 transfers one unit of A to one unit of B at rate kA, with
k = 0.01 min⁻¹. It runs independently on the two paths below. B is a
retained product in MoBi. Panacea maps its increase to the eliminated
amount in the analytical one-compartment ledger. The initial B is added
only when comparing the reported total product.

| MoBi path prefix | Initial A (µmol) | Initial B (µmol) | Volume (L) |
| --- | ---: | ---: | ---: |
| `Organism|Liver` | 30 | 5 | 10 |
| `Organism` | 40 | 10 | 1 |

The test reads all 21 checkpoints from 0 to 300 minutes at 15-minute
intervals. Aequitas converts minutes to seconds, inverse minutes to
inverse seconds, litres to cubic metres, and micromoles to moles.
The export's micromoles per litre correspond to 10⁻³ mol/m³.
The typed concentration is total A divided by the fixed volume.
The comparison covers these two reaction paths and their reported outputs.

The closed forms A = A₀ exp(−kt), B = B₀ + A₀ − A and C = A/V
give the independent interpretation of the exported values. The ledger
A + B = A₀ + B₀ follows by adding the two differential equations.
CVODES runs at absolute and relative tolerances of 10⁻¹³ and 10⁻¹²,
then at 10⁻¹⁴ and 10⁻¹³. The capture requires byte agreement across
the two runs. The public exporter stores binary32 observations and
writes round-trip decimal text. For each normal value, the two rounding
operations together contribute at most one binary32 spacing.
The captured values differ from the 60-digit closed form by at most
0.89 binary32 spacings over all retained outputs. The largest observed
absolute differences are 1.06 × 10⁻⁶ µmol for A, 3.36 × 10⁻⁶ µmol
for B, and 1.06 × 10⁻⁶ µmol/L for concentration.

The Rust comparison allows one relative binary32 epsilon for the
reference plus eight native epsilons for SI conversion and evaluation.
For kt in [0, 3], time converts exactly, relative input rate error is
at most two unit roundoffs, and the effect on decay is at most six
unit roundoffs to first order. The complementary decay evaluation,
mass and concentration products, unit scaling and positive B addition
fit within the remaining margin of the 16-unit-roundoff allowance.
The test checks the two independent concentrations, both amounts, and
conservation in each native precision. A strictly decreases and B
strictly increases at all positive checkpoints.

## Capture and replay

Use the [official ospsuite 12.4.5 release](https://github.com/Open-Systems-Pharmacology/OSPSuite-R/releases/tag/v12.4.5)
and .NET SDK 8.0.428 on Apple Silicon to reproduce the export.
The archive and source model SHA-256 values are listed below.
Run these commands from the Panacea repository root.

```sh
probe="$(mktemp -d)"
gh release download v12.4.5 --repo Open-Systems-Pharmacology/OSPSuite-R \
  --pattern 'ospsuite_12.4.5.tgz' --dir "$probe"
shasum -a 256 "$probe/ospsuite_12.4.5.tgz"
tar -xzf "$probe/ospsuite_12.4.5.tgz" -C "$probe" \
  ospsuite/lib ospsuite/extdata/simple.pkml
shasum -a 256 "$probe/ospsuite/extdata/simple.pkml"
dotnet build verification/mobi-reference/Capture.csproj \
  -p:OspLib="$probe/ospsuite/lib" -p:BaseIntermediateOutputPath="$probe/obj/" \
  -o "$probe/bin"
DYLD_LIBRARY_PATH="$probe/ospsuite/lib" \
  dotnet "$probe/bin/Capture.dll" "$probe/ospsuite/lib" \
  "$probe/ospsuite/extdata/simple.pkml" "$probe/simple.csv"
cmp "$probe/simple.csv" crates/panacea-core/tests/fixtures/mobi/simple.csv
cargo test --locked -p panacea-core --no-default-features --test mobi_reference
```

| Artifact | SHA-256 |
| --- | --- |
| `ospsuite_12.4.5.tgz` | `f4a8575cbc3f3be4bc294c7146b1a0c6573ee8688c2ec5855b466c1a2c5cf112` |
| `simple.pkml` | `df484673975bf276644f916987f793d74cdcbd67b8d8647d0a948903f6944e33` |
| [Captured CSV](../crates/panacea-core/tests/fixtures/mobi/simple.csv) | `16f0cff6cdfc68fd39754f411bf5b071c155c03f03c66981bb7c74b3c078eb64` |

The Rust replay uses the captured CSV offline at build and test time.
The OSP binaries are used for fixture reproduction outside the Rust crate.
