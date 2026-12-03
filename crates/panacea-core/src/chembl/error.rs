use core::fmt;

use crate::AffinityError;

/// JSON record whose decoding failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceRecord {
    /// ChEMBL database release status.
    Status,
    /// ChEMBL assay activity.
    Activity,
    /// ChEMBL assay protocol and assignment.
    Assay,
    /// ChEMBL molecular target.
    Target,
    /// Panacea archive envelope.
    Snapshot,
}

/// Failure to import, reconstruct, or write a qualified observation.
#[derive(Debug)]
pub enum IngestError {
    /// Malformed JSON or an incompatible field representation.
    Json {
        /// The record being parsed.
        record: SourceRecord,
        /// Original decoding error.
        error: serde_json::Error,
    },
    /// Unrecognized Panacea archive schema.
    SchemaVersion(u32),
    /// A missing or invalid required value.
    Invalid(&'static str),
    /// Conflicting identifiers or metadata across source records.
    Mismatch(&'static str),
    /// Data outside the qualified interpretation.
    Unsupported(&'static str),
    /// A projected affinity violates its scalar or provenance invariant.
    Affinity(AffinityError),
    /// Snapshot serialization or destination I/O failure.
    Write(serde_json::Error),
}

impl fmt::Display for IngestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json { record, error } => write!(f, "invalid {record:?} JSON ({error})"),
            Self::SchemaVersion(version) => write!(f, "unsupported snapshot schema {version}"),
            Self::Invalid(field) => write!(f, "missing or invalid ChEMBL field {field}"),
            Self::Mismatch(field) => write!(f, "conflicting ChEMBL field {field}"),
            Self::Unsupported(field) => write!(f, "unsupported ChEMBL field {field}"),
            Self::Affinity(error) => write!(f, "invalid affinity ({error:?})"),
            Self::Write(error) => write!(f, "could not write snapshot ({error})"),
        }
    }
}

impl std::error::Error for IngestError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Json { error, .. } | Self::Write(error) => Some(error),
            _ => None,
        }
    }
}
