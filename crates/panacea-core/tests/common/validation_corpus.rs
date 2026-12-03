use std::num::NonZeroU64;

use aequitas::systems::si::quantities::{MolarConcentration, ThermodynamicTemperature, Time};
use panacea_core::{
    AssayConditions, AssayContext, AssayError, AssayMethod, AssayReagent, CompoundId,
    ProteinConformation,
};

pub const CHEMBL: &[(&str, bool)] = &[
    ("CHEMBL1", true),
    ("CHEMBL123456", true),
    ("CHEMBL18446744073709551615", true),
    ("CHEMBL18446744073709551616", false),
    ("CHEMBL+1", false),
    ("CHEMBL100000X", false),
    ("CHEMBL001", false),
    ("CHEMBL١", false),
    ("ChEMBL1", false),
];

pub const INCHI_KEYS: &[(&str, bool)] = &[
    ("ABCDEFGHIJKLMN-ABCDEFGHIJ-A", true),
    ("ABCDEFGHIJKLMN-ABCDEFGHIK-B", true),
    ("ABCDEFGHIJKLMN-ABCDEFGHIJ-a", false),
    ("ABCDEFGHIJKLMN_ABCDEFGHIJ-A", false),
    ("ABCD3FGHIJKLMN-ABCDEFGHIJ-A", false),
    ("ABCDEFGHIJKLMN-ABCDEFGHI☃-A", false),
    ("ABCDEFGHIJKLMN-ABCDEFGHIJ", false),
    ("ABCDEFGHIJKLMN-ABCDEFGHIJ-AA", false),
];

pub struct ProteinCase {
    pub input: &'static str,
    pub expected: Option<(&'static str, Option<u32>)>,
}

pub const PROTEINS: &[ProteinCase] = &[
    ProteinCase {
        input: "P12345",
        expected: Some(("P12345", None)),
    },
    ProteinCase {
        input: "A0A023GPI8",
        expected: Some(("A0A023GPI8", None)),
    },
    ProteinCase {
        input: "P04150-2",
        expected: Some(("P04150", Some(2))),
    },
    ProteinCase {
        input: "A0A023GPI8-4294967295",
        expected: Some(("A0A023GPI8", Some(u32::MAX))),
    },
    ProteinCase {
        input: "P04150-01",
        expected: None,
    },
    ProteinCase {
        input: "P04150-4294967296",
        expected: None,
    },
    ProteinCase {
        input: "Q8A0",
        expected: None,
    },
    ProteinCase {
        input: "A0A02ÉPI8",
        expected: None,
    },
    ProteinCase {
        input: "P0A023GPI8",
        expected: None,
    },
];

const EMPTY_CONCENTRATION: AssayReagent<'static, f64> = AssayReagent {
    compound: CompoundId::PubChem(NonZeroU64::MIN),
    concentration: None,
};
const POSITIVE_CONCENTRATION: AssayReagent<'static, f64> = AssayReagent {
    concentration: Some(MolarConcentration::from_base(1.0)),
    ..EMPTY_CONCENTRATION
};
const INVALID_CONCENTRATION: AssayReagent<'static, f64> = AssayReagent {
    concentration: Some(MolarConcentration::from_base(f64::NAN)),
    ..EMPTY_CONCENTRATION
};
static REAGENTS: [AssayReagent<'static, f64>; 8] = [
    POSITIVE_CONCENTRATION,
    EMPTY_CONCENTRATION,
    POSITIVE_CONCENTRATION,
    POSITIVE_CONCENTRATION,
    EMPTY_CONCENTRATION,
    POSITIVE_CONCENTRATION,
    POSITIVE_CONCENTRATION,
    INVALID_CONCENTRATION,
];

pub fn metadata() -> [(AssayContext<'static, f64>, Result<(), AssayError>); 5] {
    let empty = AssayContext {
        method: None,
        protocol: None,
        conditions: AssayConditions::default(),
    };
    [
        (empty, Err(AssayError::MissingMethodOrProtocol)),
        (
            AssayContext {
                method: Some(AssayMethod::Reported("fluorescence binding")),
                protocol: Some("protocol"),
                conditions: AssayConditions {
                    measurement_notes: Some("calibrated response"),
                    ..empty.conditions
                },
            },
            Ok(()),
        ),
        (
            AssayContext {
                protocol: Some("\u{2003} report"),
                ..empty
            },
            Ok(()),
        ),
        (
            AssayContext {
                protocol: Some("\u{2003} \t\u{000b}"),
                ..empty
            },
            Err(AssayError::BlankProtocol),
        ),
        (
            AssayContext {
                method: Some(AssayMethod::Reported("\u{0085}")),
                protocol: Some(" "),
                ..empty
            },
            Err(AssayError::BlankMethod),
        ),
    ]
}

pub fn conditions() -> [(AssayContext<'static, f64>, Result<(), AssayError>); 5] {
    let valid = AssayContext {
        method: Some(AssayMethod::SubstrateUptake),
        protocol: Some("traceable protocol"),
        conditions: AssayConditions {
            temperature: Some(ThermodynamicTemperature::from_base(298.15)),
            substrates: &REAGENTS[..7],
            inhibitors: &REAGENTS[..7],
            incubation_duration: Some(Time::from_base(8.0)),
            conformation: Some(ProteinConformation::Reported("outward")),
            measurement_notes: Some("endpoint"),
            ..AssayConditions::default()
        },
    };
    [
        (valid, Ok(())),
        (
            AssayContext {
                conditions: AssayConditions {
                    temperature: Some(ThermodynamicTemperature::from_base(-1.0)),
                    substrates: &REAGENTS,
                    ..valid.conditions
                },
                ..valid
            },
            Err(AssayError::Temperature),
        ),
        (
            AssayContext {
                conditions: AssayConditions {
                    substrates: &REAGENTS,
                    inhibitors: &REAGENTS,
                    ..valid.conditions
                },
                ..valid
            },
            Err(AssayError::SubstrateConcentration(7)),
        ),
        (
            AssayContext {
                conditions: AssayConditions {
                    inhibitors: &REAGENTS,
                    incubation_duration: Some(Time::from_base(-1.0)),
                    ..valid.conditions
                },
                ..valid
            },
            Err(AssayError::InhibitorConcentration(7)),
        ),
        (
            AssayContext {
                conditions: AssayConditions {
                    conformation: Some(ProteinConformation::Reported(" \u{000b}")),
                    measurement_notes: Some("  "),
                    ..valid.conditions
                },
                ..valid
            },
            Err(AssayError::BlankConformation),
        ),
    ]
}
