use aequitas::systems::si::{
    quantities::{Frequency, MolarConcentration},
    units::{Hertz, MicromolePerLiter},
};
use core::num::{NonZeroU32, NonZeroU64};
use eunomia::{RealField, UnitScalar};
use panacea_core::{
    Affinity, AffinityError, AssayConditions, AssayContext, AssayMethod, AssayReagent, CompoundId,
    ConcentrationEstimate, EvidenceKind, InhibitionMode, LimitRelation, Measure, Ph, ProteinId,
    ProteinTarget, TargetId, TaxonId,
    enzyme::{
        EnzymeKineticsError, MichaelisMenten, MolarConcentrationRate, TurnoverFit, TurnoverNumber,
        TurnoverUncertainty,
    },
};
use proptest::prelude::*;
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

const SUBSTRATE: CompoundId<'static> = CompoundId::PubChem(NonZeroU64::new(4297684).unwrap());
const SOURCE: &str = "https://doi.org/10.1110/ps.03352504";

fn observation<'a, T: RealField + UnitScalar>(
    substrates: &'a [AssayReagent<'a, T>],
) -> Affinity<'a, T> {
    Affinity {
        measure: Measure::Km,
        concentration: ConcentrationEstimate::point(micromolar(T::from_integer(138))),
        compound: SUBSTRATE,
        target: TargetId::Protein(ProteinTarget {
            protein: ProteinId::new("P27487").unwrap(),
            taxon: TaxonId(NonZeroU32::new(9606).unwrap()),
        }),
        assay: AssayContext {
            method: Some(AssayMethod::EnzymeActivity),
            protocol: Some("Aertgeerts et al. (2004), Table 1B, Gly-Pro-pNA colorimetric kinetics"),
            conditions: AssayConditions {
                substrates,
                ph: Ph::new(T::from_f64(7.4)),
                expression_host: Some(TaxonId(NonZeroU32::new(7111).unwrap())),
                measurement_notes: Some(
                    "Wild-type human DPP4 extracellular domain, Hi5 expression. The assay used 1 nmol/L enzyme.",
                ),
                ..AssayConditions::default()
            },
        },
        source: SOURCE,
        evidence: EvidenceKind::Measured,
    }
}

fn micromolar<T: RealField + UnitScalar>(concentration: T) -> MolarConcentration<T> {
    MolarConcentration::from_unit::<MicromolePerLiter>(concentration)
}

fn turnover<T: RealField>(frequency: Frequency<T>) -> TurnoverNumber<'static, T> {
    TurnoverNumber {
        estimate: frequency,
        uncertainty: None,
        enzyme_basis: "enzyme molarity as reported in the colorimetric assay",
        evidence: EvidenceKind::Derived,
    }
}

fn assert_relative<T: RealField>(actual: T, expected: T, epsilon_count: i64) {
    let tolerance = T::from_integer(epsilon_count) * T::EPSILON * expected;
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:?} versus {expected:?}"
    );
}

fn published_reference<T: RealField + UnitScalar>() {
    let substrates = [AssayReagent {
        compound: SUBSTRATE,
        concentration: None,
    }];
    let km = observation::<T>(&substrates);
    let shared = km.with_assay(&km.assay);
    let (fit, enzyme) = info_span!("arrange").in_scope(|| {
        (
            TurnoverFit {
                michaelis_constant: &shared,
                turnover: turnover(Frequency::from_unit::<Hertz>(T::from_integer(24))),
            },
            micromolar(T::from_f64(0.001)),
        )
    });
    let model = MichaelisMenten::from_fit(&fit).unwrap();
    let limiting_rate: MolarConcentrationRate<T> = fit.turnover.estimate * enzyme;
    for (substrate_um, expected_nm_per_second) in
        [(46, 6.0), (138, 12.0), (414, 18.0), (1242, 21.6)]
    {
        let substrate = micromolar(T::from_integer(substrate_um));
        let (rate, doubled) = info_span!("act").in_scope(|| {
            (
                model.initial_rate(substrate, enzyme).unwrap().into_base(),
                model
                    .initial_rate(
                        substrate,
                        MolarConcentration::from_base(enzyme.into_base() + enzyme.into_base()),
                    )
                    .unwrap()
                    .into_base(),
            )
        });
        info_span!("assert").in_scope(|| {
            assert_relative(rate, T::from_f64(expected_nm_per_second * 1e-6), 8);
            assert_eq!(doubled, rate + rate);
            assert!(rate < limiting_rate.into_base());
            assert!(core::ptr::eq(model.evidence(), &fit));
            assert!(core::ptr::eq(
                model.evidence().michaelis_constant.assay,
                &km.assay
            ));
            assert_eq!(model.evidence().michaelis_constant.source, SOURCE);
            assert_eq!(model.evidence().turnover.evidence, EvidenceKind::Derived);
            assert!(model.evidence().turnover.uncertainty.is_none());

            // Undo saturation at this concentration and compare with the
            // published efficiency to its last printed digit (10^4 L/mol/s).
            let efficiency = rate / (enzyme.into_base() * substrate.into_base())
                * (T::ONE + T::from_integer(substrate_um) / T::from_integer(138));
            assert!((T::from_integer(165)..T::from_integer(175)).contains(&efficiency));
        });
    }
}

#[test]
fn published_dpp4_turnover_predicts_dimensional_initial_rates() {
    trace::traced(|| {
        published_reference::<f32>();
        published_reference::<f64>();
    });
}

fn fit_error<'source>(
    michaelis_constant: &Affinity<'source>,
    turnover: TurnoverNumber<'source, f64>,
) -> EnzymeKineticsError<'source> {
    MichaelisMenten::from_fit(&TurnoverFit {
        michaelis_constant,
        turnover,
    })
    .unwrap_err()
}

#[test]
fn invalid_fit_and_inputs_produce_specific_errors() {
    trace::traced(|| {
        let mismatched = [AssayReagent {
            compound: CompoundId::PubChem(NonZeroU64::MIN),
            concentration: None,
        }];
        let km = info_span!("arrange").in_scope(|| observation::<f64>(&[]));
        let turnover = turnover(Frequency::from_base(0.0));
        let errors = info_span!("act").in_scope(|| {
            let mut altered = km;
            altered.source = "";
            let evidence = fit_error(&altered, turnover);
            altered = km;
            altered.measure = Measure::Kd;
            let endpoint = fit_error(&altered, turnover);
            altered = km;
            altered.concentration = ConcentrationEstimate::Limit {
                threshold: micromolar(138.0),
                relation: LimitRelation::GreaterThan,
            };
            let censored = fit_error(&altered, turnover);
            altered = km;
            altered.assay.method = Some(AssayMethod::SubstrateUptake);
            let method = fit_error(&altered, turnover);
            altered = km;
            altered.assay.conditions.inhibition_mode = Some(InhibitionMode::Competitive);
            let mode = fit_error(&altered, turnover);
            altered = km;
            altered.assay.conditions.inhibitors = &mismatched;
            let inhibitor = fit_error(&altered, turnover);
            altered = km;
            altered.assay.conditions.substrates = &mismatched;
            let substrate = fit_error(&altered, turnover);
            let basis = MichaelisMenten::from_fit(&TurnoverFit {
                michaelis_constant: &km,
                turnover: TurnoverNumber {
                    enzyme_basis: " ",
                    ..turnover
                },
            })
            .unwrap_err();
            [
                evidence, endpoint, censored, method, mode, inhibitor, substrate, basis,
            ]
        });
        info_span!("assert").in_scope(|| {
            assert_eq!(
                errors,
                [
                    EnzymeKineticsError::InvalidEvidence(AffinityError::MissingSource),
                    EnzymeKineticsError::Measure(Measure::Kd),
                    EnzymeKineticsError::CensoredMichaelisConstant,
                    EnzymeKineticsError::Method(Some(AssayMethod::SubstrateUptake)),
                    EnzymeKineticsError::InhibitedAssay,
                    EnzymeKineticsError::InhibitedAssay,
                    EnzymeKineticsError::SubstrateIdentity,
                    EnzymeKineticsError::MissingEnzymeBasis,
                ]
            )
        });

        let fit = TurnoverFit {
            michaelis_constant: &km,
            turnover,
        };
        let model = MichaelisMenten::from_fit(&fit).unwrap();
        for invalid in [-1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let [
                turnover_error,
                uncertainty_error,
                substrate_error,
                enzyme_error,
            ] = {
                let span = info_span!("act");
                let _guard = span.enter();
                let mut bad_fit = fit;
                bad_fit.turnover.estimate = Frequency::from_base(invalid);
                let turnover_error = MichaelisMenten::from_fit(&bad_fit).unwrap_err();
                bad_fit = fit;
                bad_fit.turnover.uncertainty = Some(TurnoverUncertainty::StandardError(
                    Frequency::from_base(invalid),
                ));
                let uncertainty_error = MichaelisMenten::from_fit(&bad_fit).unwrap_err();
                let quantity = MolarConcentration::from_base(invalid);
                [
                    turnover_error,
                    uncertainty_error,
                    model.initial_rate(quantity, micromolar(0.0)).unwrap_err(),
                    model.initial_rate(micromolar(0.0), quantity).unwrap_err(),
                ]
            };
            info_span!("assert").in_scope(|| {
                assert_eq!(turnover_error, EnzymeKineticsError::Turnover);
                assert_eq!(uncertainty_error, EnzymeKineticsError::TurnoverUncertainty);
                assert_eq!(substrate_error, EnzymeKineticsError::SubstrateConcentration);
                assert_eq!(enzyme_error, EnzymeKineticsError::EnzymeConcentration);
            });
        }
    });
}

fn rate<T: RealField + UnitScalar>(
    kcat: T,
    km: T,
    substrate: T,
    enzyme: T,
) -> Result<T, EnzymeKineticsError<'static>> {
    let record = Affinity {
        concentration: ConcentrationEstimate::point(MolarConcentration::from_base(km)),
        ..observation(&[])
    };
    let fit = TurnoverFit {
        michaelis_constant: &record,
        turnover: turnover(Frequency::from_base(kcat)),
    };
    let model = MichaelisMenten::from_fit(&fit).unwrap();
    Ok(model
        .initial_rate(
            MolarConcentration::from_base(substrate),
            MolarConcentration::from_base(enzyme),
        )?
        .into_base())
}

fn edges<T: RealField + UnitScalar>(max: T, least: T) {
    let one = T::ONE;
    let two = one + one;
    let zero = T::ZERO;
    let cases = info_span!("arrange").in_scope(|| {
        [
            ([max, one, one, two], Ok(max)),
            ([max, max, least, max], Ok(max * least)),
            ([max, least, max, one], Ok(max)),
            ([least, one, one, max], Ok(max * least / two)),
            ([one, one, one, least], Ok(zero)),
            ([one, one, one, two * least], Ok(least)),
            ([one, one, one, T::from_integer(3) * least], Ok(two * least)),
            ([max, one, one, max], Err(EnzymeKineticsError::RateOverflow)),
            ([max, one, zero, max], Ok(zero)),
            ([max, one, max, zero], Ok(zero)),
            ([zero, one, max, max], Ok(zero)),
        ]
    });
    for ([kcat, km, substrate, enzyme], expected) in cases {
        let actual = info_span!("act").in_scope(|| rate(kcat, km, substrate, enzyme));
        info_span!("assert").in_scope(|| assert_eq!(actual, expected));
    }
}

#[test]
fn scaled_initial_rate_preserves_representable_results_and_reports_final_overflow() {
    trace::traced(|| {
        edges(f32::MAX, f32::from_bits(1));
        edges(f64::MAX, f64::from_bits(1));
    });
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 128,
        rng_seed: proptest::test_runner::RngSeed::Fixed(27487),
        failure_persistence: None,
        ..ProptestConfig::default()
    })]
    #[test]
    fn native_rates_agree_with_the_integer_reference(
        kcat in 0_u32..128, km in 1_u32..128, substrate in 0_u32..128, enzyme in 0_u32..128,
    ) {
        trace::traced(|| {
            let (numerator, denominator) = info_span!("arrange").in_scope(|| (kcat * substrate * enzyme, km + substrate));
            let actual = info_span!("act").in_scope(|| {
                let [k, h, s, e] = [kcat, km, substrate, enzyme].map(|value| value as f32);
                let single = f64::from(rate(k, h, s, e).unwrap());
                let [k, h, s, e] = [kcat, km, substrate, enzyme].map(f64::from);
                [single, rate(k, h, s, e).unwrap()]
            });
            info_span!("assert").in_scope(|| {
                let reference = f64::from(numerator) / f64::from(denominator);
                for (computed, epsilon) in actual.into_iter().zip([f64::from(f32::EPSILON), f64::EPSILON]) {
                    assert!(computed >= 0.0 && computed <= f64::from(kcat * enzyme));
                    assert!((computed - reference).abs() <= 3.0 * epsilon * reference);
                }
            });
        });
    }
}
