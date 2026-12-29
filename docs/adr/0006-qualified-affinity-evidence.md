# ADR 0006: Qualified affinity evidence

Status: Accepted

## Decision

An affinity concentration carries either a point estimate or a source-reported
limit. A limit preserves its strict or inclusive direction and supplies no point
estimate. A point can carry a standard deviation, standard error, reported
interval, or confidence interval. Preserve the stated form without deriving a
distribution, substituting an interval midpoint, or treating missing uncertainty
as zero. [NIST distinguishes standard uncertainty from interval coverage](https://www.nist.gov/pml/nist-technical-note-1297/nist-tn-1297-4-type-b-evaluation-standard-uncertainty).

Concentration and spread use Aequitas molar quantities. Finiteness and ordering
run in the native Eunomia scalar. The point or threshold must be finite and
strictly positive. A spread must be finite and nonnegative. An interval requires
finite endpoints with zero ≤ lower ≤ upper, and a confidence level in (0, 1).
The point is validated independently of interval endpoints because source
estimation and interval construction can differ. Report these raw values through
the enum variants and call `Affinity::validate` to check the complete record.
The first invalid field is reported in concentration, provenance, assay order.

Affinity records default to an inline assay. A group of observations can share an
immutable assay by instantiating the same record with a reference. Rust specializes
both forms through `Borrow<AssayContext>`. One validator serves both. Group
storage costs the size of one context plus one reference per record for the
assay portion, compared with one context per inline record. A unique assay can
remain inline to avoid the extra reference.

## Provider resolution

Panacea 0.3.0 required Aequitas `=0.5.0` and Eunomia `=0.12.1` from
crates.io. Cargo removes a Git source when packaging, and the published
Aequitas archive differed from the previous Git tree.

The [workspace manifest](../../Cargo.toml) specifies registry version ranges.
The [lockfile](../../Cargo.lock) records the
[resolved packages](../direct-response.md#response-dependencies).
A downstream application resolves its own graph. Check that the Aequitas
quantities and Panacea use the same Eunomia traits in that graph too.

## Verification

Tests exercise positive and negative scalar boundaries, censoring, qualitative
uncertainty distinctions, and the same source/assay validation for both storage
forms. A doctest constructs a molar estimate against published provider packages.
The release gate builds Panacea's packaged archive and compiles an independent
consumer using the Aequitas quantity type from crates.io. Benchmark timings
describe only the tested workloads. Binary layout is specific to the target and
compiler.
