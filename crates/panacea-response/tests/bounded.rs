//! Check an independent integer construction through the public adapter.
use aequitas::systems::si::{
    quantities::{Dimensionless, MolarConcentration},
    units::{MicromolePerLiter, MolePerLiter},
};
use asclepius::response::pharmacology::HillError;
use eunomia::{RealField, UnitScalar};
use panacea_core::{
    AssayConditions, AssayContext, AssayMethod, CompoundId, ConcentrationEstimate,
    ConcentrationUncertainty, EstimateError, EvidenceKind,
    pd::{
        CellKillAgent, CellKillAssay, CellKillExposure, CellKillFit, ExposureError, FitParameter,
    },
};
use panacea_response::{DirectCellKill, IntervalError};
use proptest::prelude::*;
use tracing::info_span;
#[path = "../../panacea-core/tests/common/trace.rs"]
mod trace;

fn assay<T: RealField>() -> CellKillAssay<'static, T> {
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

fn fit<'a, T: RealField>(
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

fn exposure<T: RealField>(lo: T, hi: T) -> CellKillExposure<'static, T> {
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

// c=a² 2^s, k=b² 2^s, h=j/2, m=r/8. The event counts r a^j
// and 8(a^j+b^j) are exact in both precisions (at most 2^24).
fn grid<T: RealField>(lo: i64, hi: i64, b: i64, j: u32, r: i64, shift: i32) {
    let concentration = |a: i64| T::from_integer(a * a).scale_binary(shift);
    let assay = assay();
    let m = T::from_integer(r).scale_binary(-3);
    let (record, range) = info_span!(
        "arrange",
        scalar = core::any::type_name::<T>(),
        lo,
        hi,
        b,
        j,
        r,
        shift
    )
    .in_scope(|| {
        (
            fit(
                &assay,
                concentration(b),
                T::from_integer(i64::from(j)).scale_binary(-1),
                m,
            ),
            exposure(concentration(lo), concentration(hi)),
        )
    });
    let model = DirectCellKill::new(&record).unwrap();
    let result = info_span!("act").in_scope(|| model.predict_interval(&range).unwrap());
    info_span!("assert").in_scope(|| {
        let lower = result.lower.into_base();
        let upper = result.upper.into_base();
        assert!(T::ZERO <= lower && lower <= upper && upper <= m);
        assert!(core::ptr::eq(result.exposure, &range));
        assert!(core::ptr::eq(result.fit, &record));
        for a in lo..=hi {
            let n = T::from_integer(r * a.pow(j));
            let d = T::from_integer(8 * (a.pow(j) + b.pow(j)));
            // The exact residual needs only its sign. No nonzero residual
            // in this normal-range grid can underflow the fused operation.
            assert!(lower.scalar_fmadd(d, -n) <= T::ZERO, "lower misses {a}");
            assert!(upper.scalar_fmadd(d, -n) >= T::ZERO, "upper misses {a}");
            if a == lo {
                assert!(n / d - lower <= T::from_integer(32) * T::EPSILON * m);
            }
            if a == hi {
                assert!(upper - n / d <= T::from_integer(32) * T::EPSILON * m);
            }
        }
        for (a, endpoint) in [lo, hi].into_iter().zip(result.endpoint_predictions) {
            let exact_call = model
                .predict(MolarConcentration::from_base(concentration(a)))
                .unwrap();
            assert_eq!(endpoint, exact_call.fraction_killed);
            assert!(lower <= endpoint.into_base() && endpoint.into_base() <= upper);
        }
    });
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        rng_seed: proptest::test_runner::RngSeed::Fixed(0xEC50_0007),
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    #[test]
    fn endpoints_and_every_interior_square_are_enclosed(
        a in 0_i64..=16, c in 0_i64..=16, b in 1_i64..=16,
        j in 1_u32..=5, r in 1_i64..=8, s in -149_i32..=119,
    ) {
        trace::traced(|| {
            grid::<f32>(a.min(c), a.max(c), b, j, r, s);
            grid::<f64>(a.min(c), a.max(c), b, j, r, s);
        });
    }
}

fn limits<T: RealField + UnitScalar>(least: T) {
    let assay = assay();
    let one = T::ONE;
    let half = one.scale_binary(-1);
    let record = fit(&assay, one, one, one);
    let model = DirectCellKill::new(&record).unwrap();
    let interval = info_span!("arrange").in_scope(|| CellKillExposure {
        uncertainty: ConcentrationUncertainty::ConfidenceInterval {
            lower: MolarConcentration::from_unit::<MolePerLiter>(T::from_f64(0.00025)),
            upper: MolarConcentration::from_unit::<MicromolePerLiter>(T::from_integer(4000)),
            level: T::from_f64(0.95),
        },
        ..exposure(T::ZERO, one)
    });
    let band = info_span!("act").in_scope(|| model.predict_interval(&interval).unwrap());
    info_span!("assert").in_scope(|| {
        let ConcentrationUncertainty::ConfidenceInterval { level, .. } = band.exposure.uncertainty
        else {
            panic!("missing reported confidence level")
        };
        assert_eq!(level, T::from_f64(0.95));
        assert!(
            (band.lower.into_base() - T::from_f64(0.2)).abs() <= T::from_integer(32) * T::EPSILON
        );
        assert!(
            (band.upper.into_base() - T::from_f64(0.8)).abs() <= T::from_integer(32) * T::EPSILON
        );
    });
    for (value, expected) in [(T::ZERO, T::ZERO), (one, half)] {
        let point = exposure(value, value);
        let band = model.predict_interval(&point).unwrap();
        assert_eq!(
            [band.lower.into_base(), band.upper.into_base()],
            [expected; 2]
        );
    }
    let tie = fit(&assay, one, one, least + least + least);
    let singleton = exposure(one, one);
    let band = DirectCellKill::new(&tie)
        .unwrap()
        .predict_interval(&singleton)
        .unwrap();
    assert_eq!(
        [band.lower.into_base(), band.upper.into_base()],
        [least, least + least]
    );
    let steep = fit(&assay, one, one / T::EPSILON, one);
    let adjacent = exposure(one - T::EPSILON.scale_binary(-1), one + T::EPSILON);
    let band = DirectCellKill::new(&steep)
        .unwrap()
        .predict_interval(&adjacent)
        .unwrap();
    // log(1-x) >= -x/(1-x), so at x = epsilon/2 the log
    // odds are at least -1/2 - epsilon/2. One epsilon below
    // the limiting fraction also covers rounding the reference.
    assert!(band.lower.into_base() <= one / (one + T::E.sqrt()) - T::EPSILON);
    // (1+1/n)^n < e gives an upper bound at n = 1/epsilon.
    assert!(band.upper.into_base() >= T::E / (one + T::E) + T::EPSILON);
    let extreme = exposure(T::ZERO, T::max_value());
    let band = model.predict_interval(&extreme).unwrap();
    assert_eq!(
        (band.lower.into_base(), band.upper.into_base()),
        (T::ZERO, one)
    );
}

#[test]
fn controls_units_ties_and_adjacent_transitions() {
    trace::traced(|| {
        limits(f32::from_bits(1));
        limits(f64::from_bits(1));
    });
}

// With k/c = 2^(8d) the odds are exactly t=2^-d. Since t < epsilon,
// t(1-epsilon) < t/(1+t) < t. Both bracketing values are representable.
fn tail<T: RealField>(least: T, d: i32) {
    let assay = assay();
    let (record, range) = info_span!("arrange").in_scope(|| {
        (
            fit(
                &assay,
                least.scale_binary(8 * d),
                T::ONE.scale_binary(-3),
                T::ONE,
            ),
            exposure(least, least),
        )
    });
    let model = DirectCellKill::new(&record).unwrap();
    let result = info_span!("act").in_scope(|| model.predict_interval(&range).unwrap());
    info_span!("assert").in_scope(|| {
        let t = T::ONE.scale_binary(-d);
        let lower = result.lower.into_base();
        let upper = result.upper.into_base();
        assert!(lower <= t * (T::ONE - T::EPSILON) && upper >= t);
        let width = T::from_integer(2 * (32 + 8 * i64::from(d))) * T::EPSILON;
        assert!((upper - lower) / t <= width);
    });
}

#[test]
fn reciprocal_overflow_retains_a_narrow_positive_tail() {
    trace::traced(|| {
        tail(f32::from_bits(1), 34);
        tail(f64::from_bits(1), 262);
    });
}

#[test]
fn a_registry_identity_can_link_distinct_evidence_sources() {
    trace::traced(|| {
        let assay = assay();
        let (record, range) = info_span!("arrange").in_scope(|| {
            let agent = CellKillAgent::Compound(CompoundId::PubChem(core::num::NonZeroU64::MIN));
            (
                CellKillFit {
                    agent,
                    ..fit(&assay, 2.0_f64, 1.0, 1.0)
                },
                CellKillExposure {
                    agent,
                    source: "Independent exposure record",
                    ..exposure(1.0, 1.0)
                },
            )
        });
        let model = DirectCellKill::new(&record).unwrap();
        let band = info_span!("act").in_scope(|| model.predict_interval(&range).unwrap());
        info_span!("assert").in_scope(|| {
            assert_eq!(band.fit.assay.source, assay.source);
            assert_eq!(band.exposure.source, range.source);
            // A single nearest float cannot enclose 1/3.
            assert!(band.lower.into_base().mul_add(3.0, -1.0) < 0.0);
            assert!(band.upper.into_base().mul_add(3.0, -1.0) > 0.0);
            assert_eq!(
                core::mem::size_of_val(&band),
                core::mem::size_of::<(&CellKillFit<f64>, &CellKillExposure<f64>, [f64; 4])>()
            );
        });
    });
}

fn diagnostics<T: RealField>(least: T) {
    let assay = assay();
    let record = info_span!("arrange").in_scope(|| fit(&assay, T::ONE, T::from_integer(2), T::ONE));
    let model = DirectCellKill::new(&record).unwrap();
    let error = |input| info_span!("act").in_scope(|| model.predict_interval(&input).unwrap_err());
    let interval = exposure(T::ZERO, T::ONE);
    info_span!("assert").in_scope(|| {
        assert_eq!(
            error(exposure(least, T::ONE)),
            IntervalError::Lower(HillError::UnresolvedPositive)
        );
        assert_eq!(
            error(exposure(T::ZERO, least)),
            IntervalError::Upper(HillError::UnresolvedPositive)
        );
        assert_eq!(
            error(exposure(least, T::ZERO)),
            IntervalError::Exposure(ExposureError::Invalid(EstimateError::Interval))
        );
        assert_eq!(
            error(CellKillExposure {
                source: "Other source",
                ..interval
            }),
            IntervalError::AgentMismatch
        );
        assert_eq!(
            error(CellKillExposure {
                agent: CellKillAgent::Reported("B"),
                ..interval
            }),
            IntervalError::AgentMismatch
        );
    });
}
#[test]
fn no_partial_interval_after_failure() {
    trace::traced(|| {
        diagnostics(f32::from_bits(1));
        diagnostics(f64::from_bits(1));
    });
}
