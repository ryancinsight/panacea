# ADR 0007: ChEMBL evidence snapshots

Status: Accepted

## Decision

The first evidence adapter accepts ChEMBL API release-status, activity, assay
and target JSON objects. The `chembl` feature supplies JSON and file-writer
integration. Panacea retains its `no_std` core with the feature off.

A version-1 snapshot retains all four original records, including fields
outside the current typed projection. Import checks the ChEMBL identifiers,
the activity–assay–target–document joins, and any activity target-taxonomy
identifier against the target record. The first qualified subset covers
standardized literature binding rows with a direct single-protein target
and one UniProt accession. Assay taxonomy and target taxonomy remain separate.
The assay accession supplies the protocol identifier. The original description
stays in the source record, and the adapter resolves blank descriptions once
when constructing the typed projection. Structured parameters that require
interpretation stay missing.
A flagged potential duplicate or data-validity comment accompanies the
observation. Callers can inspect the original records for further context.

The adapter projects one supported standardized point or one-sided limit
into the existing affinity contract. It requires a positive, finite
concentration in the chosen scalar. Unsupported endpoints, interval-valued
activities, text-valued activities, reported variants and ambiguous target
assignments return a contextual error. A source row with a confidence interval can be qualified when its mapping contract is implemented.
Absent uncertainty stays absent in the typed projection.

Both entry points require JSON objects with named members for the provider
records, each target component, and the snapshot envelope and record map.
Deserialization uses the existing typed fields directly, so repeated
projected members fail with the original record and JSON diagnostic. A
general-purpose JSON tree would allocate for source annotations and could
collapse repeated keys before validation. Unprojected fields stay in the
borrowed source JSON.

The activity's `standard_upper_value`, `standard_text_value`, `upper_value`,
`text_value`, `assay_variant_accession`, and `assay_variant_mutation`, and the
assay's `variant_sequence`, must be present and explicitly null for this
qualified subset. An omitted field leaves eligibility undetermined. A
reported interval, text value or variant remains outside the supported
subset. Optional metadata such as description and assay taxonomy can still
be absent. Version-1 snapshots from complete captures remain readable.

EMBL-EBI records the source value and the standardized value separately.
Panacea retains both and projects the standardized value with its relation
and measure. Aequitas supplies the molar scale and Eunomia applies it in the
requested native precision. A snapshot validates and stores this typed
projection once. Later reads borrow identity and assay data and copy the
small scalar result. JSON output writes the snapshot directly to a
caller-provided writer. The archive version and source release are distinct.
The source release identifies the supplied API status record.

## Verification and boundaries

The checked-in ChEMBL 37 caffeine observation joins activity 2697089,
assay CHEMBL1061436, document CHEMBL1152960 and target CHEMBL251. Its
reported 18,100 nM equals 0.0181 mol/m³ before scalar rounding. The
integration test verifies both precisions, the exact preserved source
objects, archive reload, native limit handling, missing uncertainty and
target provenance. Negative cases cover mismatched identities, unsupported
schema versions and observations, and out-of-range numerical values.

A snapshot represents one source observation. Batch import, duplicate
resolution across snapshots, and a transactional repository have separate
contracts. The caller owns the destination writer, including file replacement
and durability policy.

Version 1 is the supported archive revision. Envelope member order and
insignificant outer whitespace can vary on read. Writing emits one fixed
envelope around the exact captured JSON values. Rewriting that output in
either native precision produces identical bytes. A future envelope revision
requires an explicit decoder.

The example's optional output path stages the buffered serialization in an
exclusive temporary file alongside the destination. It publishes the file
with one atomic replacement only after validation and flush succeed. A
repeated import of the same immutable source has the same output bytes.
Concurrent writers publish complete snapshots, with the final replacement
determining the destination contents. The example does not synchronize the
file or directory to durable storage. Abrupt process termination can leave
an unreferenced staged file. A subsequent replay uses a fresh staged file.

See the [ChEMBL API documentation](https://chembl.gitbook.io/chembl-interface-documentation/web-services/chembl-data-web-services)
and the [source confidence and activity conventions](https://chembl.gitbook.io/chembl-interface-documentation/frequently-asked-questions/chembl-data-questions).
