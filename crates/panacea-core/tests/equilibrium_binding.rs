use aequitas::systems::si::{
    quantities::{MolarConcentration, ThermodynamicTemperature},
    units::{DegreeCelsius, MicromolePerLiter},
};
use core::num::{NonZeroU32, NonZeroU64};
use eunomia::{RealField, UnitScalar};
use panacea_core::{
    Affinity, AffinityError, AssayConditions, AssayContext, AssayMethod, CompoundId,
    ConcentrationEstimate, ConcentrationUncertainty, EvidenceKind, LimitRelation, Measure, Ph,
    ProteinId, ProteinTarget, TargetId, TaxonId,
    binding::{BindingError, EquilibriumBinding},
};
use proptest::prelude::*;
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

fn measurement<T: RealField + UnitScalar>() -> Affinity<'static, T> {
    Affinity {
        measure: Measure::Kd,
        concentration: ConcentrationEstimate::point(MolarConcentration::from_unit::<
            MicromolePerLiter,
        >(T::from_f64(0.046))),
        compound: CompoundId::PubChem(NonZeroU64::new(1986).unwrap()),
        target: TargetId::Protein(ProteinTarget {
            protein: ProteinId::new("P00918").unwrap(),
            taxon: TaxonId(NonZeroU32::new(9606).unwrap()),
        }),
        assay: AssayContext {
            method: Some(AssayMethod::Reported("isothermal titration calorimetry")),
            protocol: Some("Table 2 and section 4.3.2"),
            conditions: AssayConditions {
                temperature: Some(ThermodynamicTemperature::from_affine_unit::<DegreeCelsius>(
                    T::from_integer(37),
                )),
                ph: Ph::new(T::from_integer(7)),
                measurement_notes: Some(
                    "Sodium phosphate and NaCl, each 50 mM, with 2% DMSO.                      The authors report approximate twofold Kd uncertainty for ITC.",
                ),
                ..AssayConditions::default()
            },
        },
        source: "https://doi.org/10.1155/2014/638902",
        evidence: EvidenceKind::Measured,
    }
}

fn assumed<T: RealField + UnitScalar>(kd: T) -> Affinity<'static, T> {
    let mut evidence = measurement();
    evidence.concentration = ConcentrationEstimate::point(MolarConcentration::from_base(kd));
    evidence.assay = AssayContext {
        method: None,
        protocol: Some("synthetic equilibrium calculation"),
        conditions: AssayConditions::default(),
    };
    evidence.source = "analytical test inputs";
    evidence.evidence = EvidenceKind::Assumed;
    evidence
}

fn measured<T: RealField + UnitScalar>() {
    let (source, cases) = info_span!("arrange").in_scope(|| {
        (
            measurement::<T>(),
            [
                (0.0, 0.0),
                (2.3e-5, 1.0 / 3.0),
                (4.6e-5, 0.5),
                (1.38e-4, 0.75),
            ],
        )
    });
    let binding = EquilibriumBinding::from_affinity(&source).unwrap();
    let shared = source.with_assay(&source.assay);
    let shared_binding = EquilibriumBinding::from_affinity(&shared).unwrap();
    for (free_si, expected) in cases {
        let free = MolarConcentration::from_base(T::from_f64(free_si));
        let (actual, shared_result) = info_span!("act").in_scope(|| {
            (
                binding.occupancy_at(free).unwrap(),
                shared_binding.occupancy_at(free).unwrap(),
            )
        });
        info_span!("assert").in_scope(|| {
            let expected = T::from_f64(expected);
            assert_eq!(actual, shared_result);
            assert!((actual.into_base() - expected).abs() <= T::from_integer(4) * T::EPSILON);
            assert!(core::ptr::eq(binding.evidence(), &source));
            assert!(core::ptr::eq(
                shared_binding.evidence().assay,
                &source.assay
            ));
            assert_eq!(binding.evidence().evidence, EvidenceKind::Measured);
        });
    }
}

#[test]
fn replays_reported_dissociation_with_explicit_free_concentration() {
    trace::traced(|| {
        measured::<f32>();
        measured::<f64>();
    });
}

#[test]
fn rejects_unsupported_endpoints_and_preserves_assay_uncertainty() {
    trace::traced(|| {
        let source = info_span!("arrange").in_scope(measurement::<f64>);
        info_span!("act").in_scope(|| {
            for measure in [Measure::Ki, Measure::Km, Measure::Ic50, Measure::Ec50] {
                let observation = Affinity { measure, ..source };
                let result = EquilibriumBinding::from_affinity(&observation);
                info_span!("assert", ?measure).in_scope(|| {
                    assert_eq!(result.unwrap_err(), BindingError::Measure(measure));
                });
            }
            for relation in [
                LimitRelation::LessThan,
                LimitRelation::LessThanOrEqual,
                LimitRelation::GreaterThan,
                LimitRelation::GreaterThanOrEqual,
            ] {
                let observation = Affinity {
                    concentration: ConcentrationEstimate::Limit {
                        threshold: source.concentration.reference_value(),
                        relation,
                    },
                    ..source
                };
                let result = EquilibriumBinding::from_affinity(&observation);
                info_span!("assert", ?relation).in_scope(|| {
                    assert_eq!(result.unwrap_err(), BindingError::CensoredKd);
                });
            }
            let invalid = Affinity {
                source: "",
                ..source
            };
            assert_eq!(
                EquilibriumBinding::from_affinity(&invalid).unwrap_err(),
                BindingError::InvalidAffinity(AffinityError::MissingSource)
            );
            let estimate = source.concentration.reference_value();
            let uncertain = Affinity {
                concentration: ConcentrationEstimate::Point {
                    estimate,
                    uncertainty: Some(ConcentrationUncertainty::StandardError(estimate)),
                },
                evidence: EvidenceKind::Assumed,
                source: "synthetic uncertainty preservation test",
                ..source
            };
            let binding = EquilibriumBinding::from_affinity(&uncertain).unwrap();
            let central = binding.occupancy_at(estimate).unwrap();
            info_span!("assert").in_scope(|| {
                assert!(core::ptr::eq(binding.evidence(), &uncertain));
                assert_eq!(central.into_base(), 0.5);
                assert!(matches!(
                    binding.evidence().concentration,
                    ConcentrationEstimate::Point {
                        uncertainty: Some(ConcentrationUncertainty::StandardError(value)),
                        ..
                    } if value == estimate
                ));
                assert_eq!(
                    core::mem::size_of_val(&binding),
                    core::mem::size_of::<&Affinity<'_, f64>>()
                );
            });
        });
    });
}

fn boundaries<T: RealField + UnitScalar>(least: T, largest: T) {
    let cases = info_span!("arrange").in_scope(|| {
        let one = T::ONE;
        let two = T::from_integer(2);
        let four = T::from_integer(4);
        let half = one / two;
        let eps = T::EPSILON;
        [
            (one, -T::ZERO, T::ZERO),
            (largest, largest, half),
            (least, least, half),
            (one, least, least),
            (two, least, T::ZERO),
            (one, one - eps / two, half - eps / four),
            (one, one + eps, half),
            (eps / four, one, one),
            (
                T::from_integer(3) * eps / (two * four),
                one,
                one - eps / two,
            ),
            (least, largest, one),
        ]
    });
    for (kd, free, expected) in cases {
        let evidence = assumed(kd);
        let binding = EquilibriumBinding::from_affinity(&evidence).unwrap();
        let actual = info_span!("act").in_scope(|| {
            binding
                .occupancy_at(MolarConcentration::from_base(free))
                .unwrap()
                .into_base()
        });
        info_span!("assert").in_scope(|| {
            assert_eq!(actual, expected, "free {free:?}, Kd {kd:?}");
            assert!(!actual.is_sign_negative());
        });
    }
    let evidence = assumed(T::ONE);
    let binding = EquilibriumBinding::from_affinity(&evidence).unwrap();
    for invalid in [-least, -T::ONE, T::NAN, T::INFINITY, -T::INFINITY] {
        let result = info_span!("act")
            .in_scope(|| binding.occupancy_at(MolarConcentration::from_base(invalid)));
        info_span!("assert").in_scope(|| {
            assert_eq!(result, Err(BindingError::InvalidFreeConcentration));
        });
    }
}

#[test]
fn verifies_native_extremes_and_neighbors_of_half_and_one() {
    trace::traced(|| {
        boundaries(f32::from_bits(1), f32::MAX);
        boundaries(f64::from_bits(1), f64::MAX);
    });
}

fn integer_reference<T: RealField + UnitScalar>(ligand: u16, kd: u16) {
    let (observed_kd, free, expected) = info_span!("arrange").in_scope(|| {
        let total = u32::from(ligand) + u32::from(kd);
        let ligand = T::from_integer(i64::from(ligand));
        (
            assumed(T::from_integer(i64::from(kd))),
            MolarConcentration::from_base(ligand),
            ligand / T::from_integer(i64::from(total)),
        )
    });
    let result = info_span!("act").in_scope(|| {
        EquilibriumBinding::from_affinity(&observed_kd)
            .unwrap()
            .occupancy_at(free)
            .unwrap()
            .into_base()
    });
    info_span!("assert").in_scope(|| {
        assert!(result >= T::ZERO && result <= T::ONE);
        assert!((result - expected).abs() <= T::from_integer(4) * T::EPSILON * expected);
    });
}

proptest! {
    #[test]
    fn agrees_with_exact_integer_amount_ratios(ligand in any::<u16>(), kd in 1..=u16::MAX) {
        trace::traced(|| {
            integer_reference::<f32>(ligand, kd);
            integer_reference::<f64>(ligand, kd);
        });
    }
}
