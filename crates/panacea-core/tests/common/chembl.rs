use panacea_core::chembl::ChemblSources;

pub const SOURCES: ChemblSources<'static> = ChemblSources {
    status: include_str!("../fixtures/chembl37/status.json"),
    activity: include_str!("../fixtures/chembl37/activity.json"),
    assay: include_str!("../fixtures/chembl37/assay.json"),
    target: include_str!("../fixtures/chembl37/target.json"),
};
