use aequitas::{
    systems::si::{
        quantities::{AmountOfSubstance, FirstOrderRateConstant, Time, Volume},
        units::{Liter, Minute, Mole, PerMinute},
    },
    unit::{Prefixed, prefixes::Micro},
};
use eunomia::{RealField, UnitScalar};
use panacea_core::pk::OneCompartment;
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

#[path = "common/mobi.rs"]
mod mobi;
use mobi::{SAMPLES, parse_capture};

#[derive(Clone, Copy)]
struct Case {
    path: &'static str,
    volume_l: u8,
    initial_umol: [u8; 2],
    amount_columns: [usize; 2],
    concentration_column: usize,
}

const CASES: [Case; 2] = [
    Case {
        path: "Organism|Liver",
        volume_l: 10,
        initial_umol: [30, 5],
        amount_columns: [2, 3],
        concentration_column: 6,
    },
    Case {
        path: "Organism",
        volume_l: 1,
        initial_umol: [40, 10],
        amount_columns: [4, 5],
        concentration_column: 7,
    },
];

fn assert_near<T: RealField>(actual: T, expected: T, relative: T, quantity: &str) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "{quantity}: {actual:?} versus {expected:?}"
    );
}

fn replay<T: RealField + UnitScalar>(case: Case, rows: &[[f64; 8]; SAMPLES]) {
    let _case_span = info_span!(
        "case",
        path = case.path,
        scalar = core::any::type_name::<T>()
    )
    .entered();
    let (model, b0, ledger) = info_span!("arrange").in_scope(|| {
        let [a0, b0] = case.initial_umol.map(|value| {
            AmountOfSubstance::from_unit::<Prefixed<Micro, Mole>>(T::from_integer(i64::from(value)))
        });
        let volume = Volume::from_unit::<Liter>(T::from_integer(i64::from(case.volume_l)));
        let rate = FirstOrderRateConstant::from_unit::<PerMinute>(T::from_f64(0.01));
        (OneCompartment::new(a0, volume, rate).unwrap(), b0, a0 + b0)
    });
    let native_error = T::from_integer(8) * T::EPSILON;
    let export_error = T::from_f64(f64::from(f32::EPSILON));
    let [a_col, b_col] = case.amount_columns;
    let mut previous = None;
    for row in rows {
        let minutes = row[1];
        let (state, time) = info_span!("act", minutes).in_scope(|| {
            let time = Time::from_unit::<Minute>(T::from_f64(minutes));
            (model.at(time).unwrap(), time)
        });
        info_span!("assert", minutes).in_scope(|| {
            assert_eq!(time.into_base(), T::from_f64(60.0 * minutes));
            let a = state.remaining.into_base();
            let b = (b0 + state.eliminated).into_base();
            let c = state.concentration.into_base();
            // Independent SI factors for exported µmol and µmol/L.
            let expected_a = T::from_f64(row[a_col] * 1e-6);
            let expected_b = T::from_f64(row[b_col] * 1e-6);
            let expected_c = T::from_f64(row[case.concentration_column] * 1e-3);
            for (actual, expected, name) in [
                (a, expected_a, "remaining A"),
                (b, expected_b, "product B with initial history"),
                (c, expected_c, "A concentration"),
            ] {
                assert!(expected > T::ZERO);
                assert_near(actual, expected, export_error + native_error, name);
            }
            assert_near(a + b, ledger.into_base(), native_error, "Panacea ledger");
            assert_near(
                expected_a + expected_b,
                ledger.into_base(),
                export_error + native_error,
                "MoBi ledger",
            );
            if let Some((prior_a, prior_b)) = previous {
                assert!(a < prior_a && b > prior_b);
            } else {
                assert_eq!(state.eliminated.into_base(), T::ZERO);
            }
            previous = Some((a, b));
        });
    }
}

#[test]
fn independently_exported_mobi_amounts_and_concentrations_match_panacea() {
    trace::traced(|| {
        let rows = info_span!("arrange").in_scope(parse_capture);
        for case in CASES {
            replay::<f32>(case, &rows);
            replay::<f64>(case, &rows);
        }
    });
}
