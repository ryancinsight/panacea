use core::str::FromStr;

use aequitas::{
    systems::si::{
        dimensions,
        quantities::MolarConcentration,
        units::{MicromolePerLiter, Mole, MolePerCubicMeter, MolePerLiter},
    },
    unit::{
        Unit,
        prefixes::{Micro, Prefix},
    },
};
use eunomia::{RealField, UnitScalar};

use super::{IngestError, source::Activity};
use crate::{ConcentrationEstimate, LimitRelation, Measure, validation::finite_positive};

pub(super) fn standardized<T: RealField + FromStr + UnitScalar>(
    activity: &Activity<'_>,
) -> Result<(Measure, ConcentrationEstimate<T>), IngestError> {
    let measure = match activity.standard_type {
        "Ki" => Measure::Ki,
        "Kd" => Measure::Kd,
        "Km" => Measure::Km,
        "IC50" => Measure::Ic50,
        "EC50" => Measure::Ec50,
        _ => return Err(IngestError::Unsupported("standard_type")),
    };
    let unit = activity
        .standard_units
        .as_ref()
        .map(|unit| unit.0.as_ref())
        .ok_or(IngestError::Invalid("standard_units"))?;
    let scale = match unit {
        "M" => <MolePerLiter as Unit<dimensions::MolarConcentration>>::SCALE,
        "mM" => <MolePerCubicMeter as Unit<dimensions::MolarConcentration>>::SCALE,
        "uM" | "µM" | "μM" => <MicromolePerLiter as Unit<dimensions::MolarConcentration>>::SCALE,
        // A nanomole per litre is a micromole per cubic metre. Prefix
        // the coherent scale once to avoid rounding a product of scales.
        "nM" => <Micro as Prefix<Mole>>::FACTOR,
        _ => return Err(IngestError::Unsupported("standard_units")),
    };
    let value = activity
        .standard_value
        .and_then(|text| text.parse::<T>().ok())
        .filter(|&value| finite_positive(value))
        .ok_or(IngestError::Invalid("standard_value"))?;
    let concentration = MolarConcentration::from_base(value.scale_by_factor(scale));
    let relation = match activity.standard_relation {
        Some("=") => return Ok((measure, ConcentrationEstimate::point(concentration))),
        Some("<") => LimitRelation::LessThan,
        Some("<=") => LimitRelation::LessThanOrEqual,
        Some(">") => LimitRelation::GreaterThan,
        Some(">=") => LimitRelation::GreaterThanOrEqual,
        Some(_) => return Err(IngestError::Unsupported("standard_relation")),
        None => return Err(IngestError::Invalid("standard_relation")),
    };
    Ok((
        measure,
        ConcentrationEstimate::Limit {
            threshold: concentration,
            relation,
        },
    ))
}
