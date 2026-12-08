use serde::Deserialize;
use serde_json::value::RawValue;

use super::{IngestError, Object, SourceRecord, parse, parse_object};

#[derive(Deserialize)]
pub(in crate::chembl) struct TargetRecord<'a, C> {
    pub target_chembl_id: &'a str,
    pub tax_id: u32,
    pub target_type: &'a str,
    pub species_group_flag: bool,
    pub target_components: C,
}

impl<'a, C> TargetRecord<'a, C> {
    fn map_components<U>(self, decode: impl FnOnce(C) -> U) -> TargetRecord<'a, U> {
        TargetRecord {
            target_chembl_id: self.target_chembl_id,
            tax_id: self.tax_id,
            target_type: self.target_type,
            species_group_flag: self.species_group_flag,
            target_components: decode(self.target_components),
        }
    }
}

#[derive(Deserialize)]
pub(in crate::chembl) struct Component<'a> {
    pub accession: &'a str,
    pub component_type: &'a str,
}

type SingleComponent<'a> = [Object<Component<'a>>; 1];
pub(in crate::chembl) type Target<'a> = TargetRecord<'a, Result<Component<'a>, IngestError>>;

pub(in crate::chembl) fn parse_target(input: &str) -> Result<Target<'_>, IngestError> {
    let typed = parse_object::<TargetRecord<'_, SingleComponent<'_>>>(input, SourceRecord::Target);
    match typed {
        Ok(target) => Ok(target.map_components(|[Object(component)]| Ok(component))),
        Err(_) => recover_diagnostic(input),
    }
}

#[cold]
#[inline(never)]
fn recover_diagnostic(input: &str) -> Result<Target<'_>, IngestError> {
    // Preserve outer-record diagnostics and the component-relative JSON
    // location. The caller checks joins and target eligibility before
    // surfacing a component error.
    let target: TargetRecord<'_, &RawValue> = parse_object(input, SourceRecord::Target)?;
    Ok(target.map_components(|raw| {
        parse::<SingleComponent<'_>>(raw.get(), SourceRecord::Target)
            .map(|[Object(component)]| component)
    }))
}
