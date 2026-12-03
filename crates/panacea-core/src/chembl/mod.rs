//! Qualified ChEMBL literature binding observations and versioned snapshots.

mod error;
mod estimate;
mod source;

use core::{
    num::{NonZeroU32, NonZeroU64},
    str::FromStr,
};
use std::{borrow::Cow, io::Write};

use eunomia::{RealField, UnitScalar};
use serde::{Deserialize, Serialize};

use crate::{
    Affinity, AssayConditions, AssayContext, ChemblId, CompoundId, ConcentrationEstimate,
    EvidenceKind, Measure, ProteinId, ProteinTarget, TargetId, TaxonId,
    validation::{has_text, parse_chembl_accession, parse_positive_decimal},
};

pub use error::{IngestError, SourceRecord};
use source::{Activity, Assay, Component, Object, RawSources, Status, Target, parse, parse_object};

const SCHEMA_VERSION: u32 = 1;

/// Individual ChEMBL API response objects captured for one observation.
#[derive(Clone, Copy, Debug)]
pub struct ChemblSources<'a> {
    /// Release status object from the status endpoint.
    pub status: &'a str,
    /// An activity object from the activity endpoint.
    pub activity: &'a str,
    /// Joined assay object from the assay endpoint.
    pub assay: &'a str,
    /// Joined target object from the target endpoint.
    pub target: &'a str,
}

/// Source record identifiers and flags for one projected observation.
#[derive(Debug, PartialEq, Eq)]
pub struct ChemblProvenance<'a> {
    /// Release reported by the supplied status record.
    pub release: &'a str,
    /// ChEMBL activity primary key.
    pub activity_id: NonZeroU64,
    /// ChEMBL assay accession.
    pub assay_id: &'a str,
    /// ChEMBL document accession.
    pub document_id: &'a str,
    /// ChEMBL target accession.
    pub target_id: &'a str,
    /// Reported assay organism, independent of the target's organism.
    pub assay_taxon: Option<TaxonId>,
    /// ChEMBL's potential duplicate flag.
    pub potential_duplicate: Option<bool>,
    /// ChEMBL's reported validity comment, when available.
    pub data_validity_comment: Option<Cow<'a, str>>,
}

/// One validated observation together with the original ChEMBL source records.
///
/// Identity and source JSON borrow the input. Description and validity text
/// allocate only when JSON escapes require decoding.
#[derive(Debug)]
pub struct ChemblEvidence<'a, T: RealField = f64> {
    raw: RawSources<'a>,
    provenance: ChemblProvenance<'a>,
    description: Option<Cow<'a, str>>,
    compound: ChemblId<'a>,
    target: ProteinTarget<'a>,
    measure: Measure,
    concentration: ConcentrationEstimate<T>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Snapshot<'a> {
    schema_version: u32,
    #[serde(borrow, deserialize_with = "source::deserialize_object")]
    records: RawSources<'a>,
}

impl<'a, T: RealField + FromStr + UnitScalar> ChemblEvidence<'a, T> {
    /// Validate and join the supplied records in the requested scalar precision.
    ///
    /// # Errors
    /// Returns an error for invalid, conflicting, or unsupported source data.
    pub fn ingest(sources: ChemblSources<'a>) -> Result<Self, IngestError> {
        Self::from_records(RawSources {
            status: parse(sources.status, SourceRecord::Status)?,
            activity: parse(sources.activity, SourceRecord::Activity)?,
            assay: parse(sources.assay, SourceRecord::Assay)?,
            target: parse(sources.target, SourceRecord::Target)?,
        })
    }

    /// Reload and revalidate a versioned snapshot in the requested precision.
    ///
    /// # Errors
    /// Returns an error for an invalid envelope, schema version, or source record.
    pub fn read_snapshot(json: &'a str) -> Result<Self, IngestError> {
        let snapshot: Snapshot<'a> = parse_object(json, SourceRecord::Snapshot)?;
        if snapshot.schema_version != SCHEMA_VERSION {
            return Err(IngestError::SchemaVersion(snapshot.schema_version));
        }
        Self::from_records(snapshot.records)
    }

    fn from_records(raw: RawSources<'a>) -> Result<Self, IngestError> {
        let status: Status<'a> = parse_object(raw.status.get(), SourceRecord::Status)?;
        let activity: Activity<'a> = parse_object(raw.activity.get(), SourceRecord::Activity)?;
        let assay: Assay<'a> = parse_object(raw.assay.get(), SourceRecord::Assay)?;
        let target: Target<'a> = parse_object(raw.target.get(), SourceRecord::Target)?;
        let mut provenance = join(&status, &activity, &assay, &target)?;
        let compound = ChemblId::new(activity.molecule_chembl_id)
            .ok_or(IngestError::Invalid("molecule_chembl_id"))?;
        let target = protein_target(&target, &activity)?;
        let (measure, concentration) = estimate::standardized(&activity)?;
        provenance.data_validity_comment = activity.data_validity_comment.map(|comment| comment.0);
        let description = assay
            .description
            .map(|description| description.0)
            .filter(|description| has_text(description));
        let evidence = Self {
            raw,
            provenance,
            description,
            compound,
            target,
            measure,
            concentration,
        };
        evidence
            .affinity()
            .validate()
            .map_err(IngestError::Affinity)?;
        Ok(evidence)
    }
}

impl<T: RealField> ChemblEvidence<'_, T> {
    /// Borrow the validated typed projection of the standardized source value.
    #[inline]
    #[must_use]
    pub fn affinity(&self) -> Affinity<'_, T> {
        Affinity {
            measure: self.measure,
            concentration: self.concentration,
            compound: CompoundId::Chembl(self.compound),
            target: TargetId::Protein(self.target),
            assay: AssayContext {
                method: None,
                protocol: Some(self.provenance.assay_id),
                conditions: AssayConditions {
                    measurement_notes: self.description.as_deref(),
                    ..AssayConditions::default()
                },
            },
            source: self.provenance.document_id,
            evidence: EvidenceKind::Measured,
        }
    }

    /// Borrow the provenance and source quality flags.
    #[must_use]
    pub fn provenance(&self) -> &ChemblProvenance<'_> {
        &self.provenance
    }

    /// Borrow the preserved API JSON objects.
    #[must_use]
    pub fn source_json(&self) -> ChemblSources<'_> {
        ChemblSources {
            status: self.raw.status.get(),
            activity: self.raw.activity.get(),
            assay: self.raw.assay.get(),
            target: self.raw.target.get(),
        }
    }

    /// Stream the versioned archive to a caller-owned destination.
    ///
    /// The caller controls buffering, atomic replacement and durability. A
    /// failed write can leave a prefix of the snapshot in the destination.
    ///
    /// # Errors
    /// Returns an error if serialization or writing fails.
    pub fn write_snapshot<W: Write>(&self, writer: W) -> Result<(), IngestError> {
        serde_json::to_writer(
            writer,
            &Snapshot {
                schema_version: SCHEMA_VERSION,
                records: self.raw,
            },
        )
        .map_err(IngestError::Write)
    }
}

fn join<'a>(
    status: &Status<'a>,
    activity: &Activity<'a>,
    assay: &Assay<'a>,
    target: &Target<'a>,
) -> Result<ChemblProvenance<'a>, IngestError> {
    for (field, id) in [
        ("assay_chembl_id", activity.assay_chembl_id),
        ("target_chembl_id", activity.target_chembl_id),
        ("document_chembl_id", activity.document_chembl_id),
    ] {
        if parse_chembl_accession(id).is_none() {
            return Err(IngestError::Invalid(field));
        }
    }
    if activity.assay_chembl_id != assay.assay_chembl_id {
        return Err(IngestError::Mismatch("assay_chembl_id"));
    }
    if activity.target_chembl_id != target.target_chembl_id
        || assay.target_chembl_id != target.target_chembl_id
    {
        return Err(IngestError::Mismatch("target_chembl_id"));
    }
    if activity.document_chembl_id != assay.document_chembl_id {
        return Err(IngestError::Mismatch("document_chembl_id"));
    }
    if status
        .chembl_db_version
        .strip_prefix("ChEMBL_")
        .and_then(parse_positive_decimal::<NonZeroU32>)
        .is_none()
    {
        return Err(IngestError::Invalid("chembl_db_version"));
    }
    if activity.assay_type != assay.assay_type || activity.src_id != assay.src_id {
        return Err(IngestError::Mismatch("assay type or source"));
    }
    if assay.assay_type != "B" || assay.src_id != 1 || activity.standard_flag != 1 {
        return Err(IngestError::Unsupported(
            "standardized literature binding activity",
        ));
    }
    if assay.confidence_score != 9 || assay.relationship_type != "D" {
        return Err(IngestError::Unsupported("direct target assignment"));
    }
    if activity.standard_upper_value.is_some()
        || activity.standard_text_value.is_some()
        || activity.upper_value.is_some()
        || activity.text_value.is_some()
    {
        return Err(IngestError::Unsupported("standard interval or text"));
    }
    if activity.assay_variant_accession.is_some()
        || activity.assay_variant_mutation.is_some()
        || assay.variant_sequence.is_some()
    {
        return Err(IngestError::Unsupported("target variant"));
    }
    let activity_id =
        NonZeroU64::new(activity.activity_id).ok_or(IngestError::Invalid("activity_id"))?;
    let potential_duplicate = match activity.potential_duplicate {
        Some(0) => Some(false),
        Some(1) => Some(true),
        None => None,
        Some(_) => return Err(IngestError::Invalid("potential_duplicate")),
    };
    let assay_taxon = assay
        .assay_tax_id
        .map(|id| {
            NonZeroU32::new(id)
                .map(TaxonId)
                .ok_or(IngestError::Invalid("assay_tax_id"))
        })
        .transpose()?;
    Ok(ChemblProvenance {
        release: status.chembl_db_version,
        activity_id,
        assay_id: assay.assay_chembl_id,
        document_id: activity.document_chembl_id,
        target_id: target.target_chembl_id,
        assay_taxon,
        potential_duplicate,
        data_validity_comment: None,
    })
}

fn protein_target<'a>(
    target: &Target<'a>,
    activity: &Activity<'a>,
) -> Result<ProteinTarget<'a>, IngestError> {
    if target.target_type != "SINGLE PROTEIN" || target.species_group_flag {
        return Err(IngestError::Unsupported("single-protein target"));
    }
    let tax_id = NonZeroU32::new(target.tax_id).ok_or(IngestError::Invalid("target tax_id"))?;
    if let Some(reported) = activity.target_tax_id {
        let reported =
            parse_positive_decimal(reported).ok_or(IngestError::Invalid("target_tax_id"))?;
        if tax_id != reported {
            return Err(IngestError::Mismatch("target_tax_id"));
        }
    }
    let [Object(component)]: [Object<Component<'a>>; 1] =
        parse(target.target_components.get(), SourceRecord::Target)?;
    if component.component_type != "PROTEIN" {
        return Err(IngestError::Unsupported("target component type"));
    }
    let protein =
        ProteinId::new(component.accession).ok_or(IngestError::Invalid("target accession"))?;
    Ok(ProteinTarget {
        protein,
        taxon: TaxonId(tax_id),
    })
}
