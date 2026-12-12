use aequitas::systems::si::quantities::{Dimensionless, MolarConcentration};
use eunomia::RealField;
use panacea_core::{
    AssayConditions, AssayContext, AssayMethod, ConcentrationEstimate, ConcentrationUncertainty,
    EvidenceKind,
    pd::{CellKillAgent, CellKillAssay, CellKillExposure, CellKillFit, FitParameter},
};

pub(super) fn assay<T: RealField>() -> CellKillAssay<'static, T> {
    CellKillAssay {
        source: "Integer odds reference",
        specimen: "Synthetic population",
        control_basis: "Untreated survival normalized to one",
        context: AssayContext {
            method: Some(AssayMethod::FunctionalResponse),
            protocol: Some("Fixed Hill parameters"),
            conditions: AssayConditions::default(),
        },
        taxon: None,
    }
}

pub(super) fn fit<'a, T: RealField>(
    assay: &'a CellKillAssay<'static, T>,
    midpoint: T,
    h: T,
    m: T,
) -> CellKillFit<'a, 'static, T> {
    let parameter = |value| FitParameter {
        value: Dimensionless::from_base(value),
        evidence: EvidenceKind::Assumed,
        uncertainty: None,
    };
    CellKillFit {
        assay,
        agent: CellKillAgent::Reported("A"),
        ec50: ConcentrationEstimate::point(MolarConcentration::from_base(midpoint)),
        ec50_evidence: EvidenceKind::Assumed,
        hill: parameter(h),
        maximum: parameter(m),
    }
}

pub(super) fn exposure<T: RealField>(lo: T, hi: T) -> CellKillExposure<'static, T> {
    CellKillExposure {
        agent: CellKillAgent::Reported("A"),
        source: "Integer odds reference",
        evidence: EvidenceKind::Assumed,
        uncertainty: ConcentrationUncertainty::ReportedInterval {
            lower: MolarConcentration::from_base(lo),
            upper: MolarConcentration::from_base(hi),
        },
    }
}
