//! Independent synergy 1.0.0 direct and combination predictions.
use aequitas::systems::si::{
    quantities::{Dimensionless, MolarConcentration},
    units::{MicromolePerLiter, MolePerLiter},
};
use eunomia::{RealField, UnitScalar};
use panacea_core::{
    AssayConditions, AssayContext, AssayMethod, ConcentrationEstimate, EvidenceKind,
    pd::{CellKillAgent, CellKillAssay, CellKillFit, CellKillPanel, FitError, FitParameter},
};
use panacea_response::{DirectCellKill, DirectError};
use tracing::info_span;

#[path = "../../panacea-core/tests/common/trace.rs"]
mod trace;

fn replay<T: RealField + UnitScalar>() {
    let assay = CellKillAssay {
        context: AssayContext {
            method: Some(AssayMethod::FunctionalResponse),
            protocol: Some("synergy 1.0.0 Hill with zero baseline"),
            conditions: AssayConditions::default(),
        },
        source: "https://doi.org/10.1093/bioinformatics/btaa826",
        specimen: "Synthetic matched population",
        control_basis: "Untreated survival normalized to one",
        taxon: None,
    };
    let parameter = |value| FitParameter {
        value: Dimensionless::from_base(T::from_f64(value)),
        evidence: EvidenceKind::Assumed,
        uncertainty: None,
    };
    let fits = info_span!("arrange", scalar = core::any::type_name::<T>()).in_scope(|| {
        [("A", 2e-6, 1.5, 0.875), ("B", 2.5e-7, 2.0, 0.625)].map(|(name, midpoint, h, m)| {
            CellKillFit {
                assay: &assay,
                agent: CellKillAgent::Reported(name),
                ec50: ConcentrationEstimate::point(MolarConcentration::from_unit::<MolePerLiter>(
                    T::from_f64(midpoint),
                )),
                ec50_evidence: EvidenceKind::Assumed,
                hill: parameter(h),
                maximum: parameter(m),
            }
        })
    });
    let curves = fits.each_ref().map(|fit| DirectCellKill::new(fit).unwrap());
    // concentration in µmol/L, effect A, effect B, Bliss effect
    for [dose, a, b, combined] in [
        [0., 0., 0., 0.],
        [
            0.0625,
            0.004807181584697611,
            0.03676470588235294,
            0.04139515284996609,
        ],
        [0.25, 0.03703324828419438, 0.3125, 0.3379603581953836],
        [0.5, 0.09722222222222221, 0.5, 0.5486111111111112],
        [
            1.,
            0.22855339059327373,
            0.5882352941176471,
            0.6823455137737009,
        ],
        [2., 0.4375, 0.6153846153846154, 0.7836538461538461],
        [
            4.,
            0.6464466094067263,
            0.622568093385214,
            0.8665576696982585,
        ],
        [8., 0.7777777777777777, 0.624390243902439, 0.916531165311653],
        [
            16.,
            0.8379667517158057,
            0.6248474493531853,
            0.9392128136165959,
        ],
    ] {
        let exposure = MolarConcentration::from_unit::<MicromolePerLiter>(T::from_f64(dose));
        let (records, expected) = info_span!("act", dose).in_scope(|| {
            let records = curves
                .each_ref()
                .map(|curve| curve.predict(exposure).unwrap());
            let expected = CellKillPanel {
                assay: &assay,
                monotherapies: &records,
            }
            .expected_kill()
            .unwrap();
            (records, expected)
        });
        info_span!("assert").in_scope(|| {
            for (index, record) in records.iter().enumerate() {
                assert!(core::ptr::eq(curves[index].fit(), &fits[index]));
                assert_eq!(record.agent, fits[index].agent);
                assert_eq!(record.concentration, Some(exposure));
                assert_eq!(record.evidence, EvidenceKind::Predicted);
                assert_eq!(record.uncertainty, None);
                let error = (record.fraction_killed.into_base() - T::from_f64([a, b][index])).abs();
                assert!(
                    error <= T::from_integer(12) * T::EPSILON,
                    "{dose} {index} {error:?}"
                );
            }
            assert!(
                (expected.into_base() - T::from_f64(combined)).abs()
                    <= T::from_integer(32) * T::EPSILON
            );
        });
    }
    let invalid_fit = CellKillFit {
        hill: parameter(0.0),
        ..fits[0]
    };
    let (rejected, exposures, lost) = info_span!("act").in_scope(|| {
        let rejected = DirectCellKill::new(&invalid_fit).unwrap_err();
        let exposures = [-T::ONE, T::NAN, T::INFINITY].map(|invalid| {
            curves[0]
                .predict(MolarConcentration::from_base(invalid))
                .unwrap_err()
        });
        // For this squared response a concentration of 1/MAX is
        // representable, but its response lies below the scalar range.
        let lost = curves[1]
            .predict(MolarConcentration::from_base(T::ONE / T::max_value()))
            .unwrap_err();
        (rejected, exposures, lost)
    });
    info_span!("assert").in_scope(|| {
        use asclepius::{ResponseError, ValueConstraint, ValueKind};
        assert_eq!(rejected, DirectError::Fit(FitError::Hill));
        // Each rejected concentration is reported in mol/m³ with its role
        // and violated domain. The rejected scalar is returned unchanged.
        for (error, invalid) in exposures.into_iter().zip([-T::ONE, T::NAN, T::INFINITY]) {
            let ResponseError::InvalidValue(source) = error else {
                panic!("{error:?} is not an invalid observation");
            };
            assert_eq!(source.kind(), ValueKind::HillObservation);
            assert_eq!(source.constraint(), ValueConstraint::FiniteNonNegative);
            let value = *source.value();
            assert!(value == invalid || (value.is_nan() && invalid.is_nan()));
        }
        assert_eq!(
            lost,
            ResponseError::UnresolvedPositive {
                kind: ValueKind::Probability
            }
        );
        // One borrow plus the three validated parameter scalars, allowing
        // the target ABI to supply any required padding.
        assert_eq!(
            core::mem::size_of_val(&curves[0]),
            core::mem::size_of::<(&CellKillFit<T>, [T; 3])>()
        );
    });
}

#[test]
fn direct_predictions_compose_at_matched_exposures() {
    trace::traced(|| {
        replay::<f32>();
        replay::<f64>();
    });
}
