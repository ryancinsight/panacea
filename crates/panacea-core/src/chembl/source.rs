use core::{fmt, marker::PhantomData};
use std::borrow::Cow;

use serde::{
    Deserialize, Deserializer, Serialize,
    de::{MapAccess, Visitor, value::MapAccessDeserializer},
};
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

pub(super) fn parse_object<'a, T: Deserialize<'a>>(
    input: &'a str,
    record: SourceRecord,
) -> Result<T, IngestError> {
    parse(input, record).map(|Object(value)| value)
}

/// Require named members without buffering or copying the JSON object.
pub(super) struct Object<T>(pub T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserialize_object(deserializer).map(Self)
    }
}

pub(super) fn deserialize_object<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct ObjectVisitor<T>(PhantomData<T>);

    impl<'de, T: Deserialize<'de>> Visitor<'de> for ObjectVisitor<T> {
        type Value = T;

        fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
            formatter.write_str("a JSON object")
        }

        fn visit_map<M: MapAccess<'de>>(self, map: M) -> Result<T, M::Error> {
            T::deserialize(MapAccessDeserializer::new(map))
        }
    }

    deserializer.deserialize_map(ObjectVisitor(PhantomData))
}

// An explicit null reports absence. Omitting a qualification field can hide
// a disqualifying value, so require that these fields were actually captured.
fn reported<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<&'de RawValue>, D::Error> {
    Option::deserialize(deserializer)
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
    #[serde(borrow, deserialize_with = "reported")]
    pub standard_upper_value: Option<&'a RawValue>,
    #[serde(borrow, deserialize_with = "reported")]
    pub standard_text_value: Option<&'a RawValue>,
    #[serde(borrow, deserialize_with = "reported")]
    pub upper_value: Option<&'a RawValue>,
    #[serde(borrow, deserialize_with = "reported")]
    pub text_value: Option<&'a RawValue>,
    #[serde(borrow, deserialize_with = "reported")]
    pub assay_variant_accession: Option<&'a RawValue>,
    #[serde(borrow, deserialize_with = "reported")]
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
    #[serde(borrow, deserialize_with = "reported")]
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
