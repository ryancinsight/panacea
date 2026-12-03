use std::borrow::Cow;

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use super::{IngestError, SourceRecord};

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RawSources<'a> {
    #[serde(borrow)]
    pub status: &'a RawValue,
    #[serde(borrow)]
    pub activity: &'a RawValue,
    #[serde(borrow)]
    pub assay: &'a RawValue,
    #[serde(borrow)]
    pub target: &'a RawValue,
}

pub(super) fn parse<'a, T: Deserialize<'a>>(
    input: &'a str,
    record: SourceRecord,
) -> Result<T, IngestError> {
    serde_json::from_str(input).map_err(|error| IngestError::Json { record, error })
}

#[derive(Deserialize)]
pub(super) struct Status<'a> {
    pub chembl_db_version: &'a str,
}

#[derive(Deserialize)]
pub(super) struct Activity<'a> {
    pub activity_id: u64,
    pub assay_chembl_id: &'a str,
    pub molecule_chembl_id: &'a str,
    pub target_chembl_id: &'a str,
    pub target_tax_id: Option<&'a str>,
    pub document_chembl_id: &'a str,
    pub assay_type: &'a str,
    pub src_id: u32,
    pub standard_flag: u8,
    pub standard_type: &'a str,
    pub standard_value: Option<&'a str>,
    pub standard_relation: Option<&'a str>,
    #[serde(borrow)]
    pub standard_units: Option<Text<'a>>,
    #[serde(borrow)]
    pub standard_upper_value: Option<&'a RawValue>,
    #[serde(borrow)]
    pub standard_text_value: Option<&'a RawValue>,
    #[serde(borrow)]
    pub upper_value: Option<&'a RawValue>,
    #[serde(borrow)]
    pub text_value: Option<&'a RawValue>,
    #[serde(borrow)]
    pub assay_variant_accession: Option<&'a RawValue>,
    #[serde(borrow)]
    pub assay_variant_mutation: Option<&'a RawValue>,
    pub potential_duplicate: Option<u8>,
    #[serde(borrow)]
    pub data_validity_comment: Option<Text<'a>>,
}

#[derive(Deserialize)]
pub(super) struct Assay<'a> {
    pub assay_chembl_id: &'a str,
    pub target_chembl_id: &'a str,
    pub document_chembl_id: &'a str,
    pub assay_type: &'a str,
    pub confidence_score: u8,
    pub relationship_type: &'a str,
    pub src_id: u32,
    pub assay_tax_id: Option<u32>,
    #[serde(borrow)]
    pub description: Option<Text<'a>>,
    #[serde(borrow)]
    pub variant_sequence: Option<&'a RawValue>,
}

#[derive(Deserialize)]
pub(super) struct Target<'a> {
    pub target_chembl_id: &'a str,
    pub tax_id: u32,
    pub target_type: &'a str,
    pub species_group_flag: bool,
    #[serde(borrow)]
    pub target_components: &'a RawValue,
}

#[derive(Deserialize)]
pub(super) struct Component<'a> {
    pub accession: &'a str,
    pub component_type: &'a str,
}

#[derive(Deserialize)]
#[serde(transparent)]
pub(super) struct Text<'a>(#[serde(borrow)] pub Cow<'a, str>);
