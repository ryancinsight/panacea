#![cfg(feature = "pharmacodynamics")]
use aequitas::systems::si::quantities::{AmountOfSubstance, FirstOrderRateConstant, Time, Volume};
use panacea_core::{
    EvidenceKind,
    pd::{CellKillAgent, CourseError as Error, ExposureCourse, TracerExposure},
    pk::OneCompartment,
};
use tracing::info_span;
#[path = "common/trace.rs"]
mod trace;

#[test]
fn validate_entire_clock_and_all_tracers_before_sampling() {
    trace::traced(|| {
        let pk = info_span!("arrange").in_scope(|| {
            OneCompartment::new(
                AmountOfSubstance::from_base(3.0_f64),
                Volume::from_base(2.0),
                FirstOrderRateConstant::from_base(0.25),
            )
            .unwrap()
        });
        let [a, b] = ["A", "B"].map(|label| TracerExposure {
            agent: CellKillAgent::Reported(label),
            source: "analytical fixture",
            evidence: EvidenceKind::Assumed,
            model: &pk,
        });
        let validate = |tracers: [TracerExposure<'_, '_, f64>; 2], times: &[Time<f64>]| {
            info_span!("act").in_scope(|| {
                ExposureCourse {
                    origin: horae::time::Instant::new(Time::from_base(0.)).unwrap(),
                    tracers: &tracers,
                    offsets: times,
                }
                .validate()
            })
        };
        info_span!("assert").in_scope(|| {
            let t = Time::from_base;
            let good = [
                t(-0.),
                t(f64::from_bits(1)),
                t(1.),
                t(1.0_f64.next_up()),
                t(f64::MAX),
            ];
            assert_eq!(validate([a, b], &good), Ok(()));
            assert_eq!(validate([a, b], &[t(3.)]), Ok(()));
            assert_eq!(validate([a, b], &[]), Err(Error::EmptySchedule));
            for bad in [
                f64::NEG_INFINITY,
                -f64::from_bits(1),
                f64::NAN,
                f64::INFINITY,
            ] {
                assert_eq!(
                    validate([a, b], &[t(0.), t(1.), t(bad)]),
                    Err(Error::InvalidTime { index: 2 })
                );
            }
            for bad in [1., 1.0_f64.next_down()] {
                assert_eq!(
                    validate([a, b], &[t(0.), t(1.), t(bad)]),
                    Err(Error::UnorderedTime { index: 2 })
                );
            }
            assert_eq!(
                validate([a, b], &[t(-0.), t(0.)]),
                Err(Error::UnorderedTime { index: 1 })
            );
            assert_eq!(
                ExposureCourse {
                    origin: horae::time::Instant::new(Time::from_base(0.)).unwrap(),
                    tracers: &[],
                    offsets: &good
                }
                .validate(),
                Err(Error::NoTracers)
            );
            assert_eq!(
                validate([a, a], &good),
                Err(Error::DuplicateAgent {
                    first: 0,
                    repeated: 1
                })
            );
            assert_eq!(
                validate([a, TracerExposure { source: "  ", ..b }], &good),
                Err(Error::MissingSource { agent: 1 })
            );
            assert_eq!(
                validate(
                    [
                        TracerExposure {
                            agent: CellKillAgent::Reported(" "),
                            ..a
                        },
                        b
                    ],
                    &good
                ),
                Err(Error::BlankAgent { agent: 0 })
            );
        });
    });
}
