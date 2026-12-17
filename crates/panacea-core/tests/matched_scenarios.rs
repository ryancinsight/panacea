#![cfg(feature = "pharmacodynamics")]
use aequitas::systems::si::quantities::{AmountOfSubstance, FirstOrderRateConstant, Time, Volume};
use panacea_core::{
    EvidenceKind,
    pd::{
        CellKillAgent, CourseError, ExposureCourse, ExposureScenario, ScenarioSetError as Error,
        TracerExposure,
    },
    pk::OneCompartment,
};
use tracing::info_span;
#[path = "common/trace.rs"]
mod trace;

#[test]
fn qualify_the_whole_set_before_using_a_scenario() {
    trace::traced(|| {
        let pk = info_span!("arrange").in_scope(|| {
            OneCompartment::new(
                AmountOfSubstance::from_base(2.),
                Volume::from_base(1.),
                FirstOrderRateConstant::from_base(0.5),
            )
            .unwrap()
        });
        let tracers = [TracerExposure {
            agent: CellKillAgent::Reported("A"),
            source: "experiment",
            model: &pk,
            evidence: EvidenceKind::Assumed,
        }];
        let times = [0., 1.0_f64].map(Time::from_base);
        let course = ExposureCourse {
            origin: horae::time::Instant::new(Time::from_base(0.)).unwrap(),
            tracers: &tracers,
            offsets: &times,
        };
        let first = ExposureScenario {
            id: "one",
            source: "matched observation",
            course,
            evidence: EvidenceKind::Derived,
        };
        let second = ExposureScenario { id: "two", ..first };
        let check =
            |row| info_span!("act").in_scope(|| ExposureScenario::validate_set(&[first, row]));
        info_span!("assert").in_scope(|| {
            assert_eq!(
                ExposureScenario::<f64, 1>::validate_set(&[]),
                Err(Error::Empty)
            );
            assert_eq!(check(second), Ok(()));
            // The same offset pointer cannot certify the input instant.
            for (start, expected) in [
                (-0.0, Ok(())),
                (0.0_f64.next_up(), Err(Error::ClockMismatch { scenario: 1 })),
            ] {
                let origin = horae::time::Instant::new(Time::from_base(start)).unwrap();
                assert_eq!(
                    check(ExposureScenario {
                        course: ExposureCourse { origin, ..course },
                        ..second
                    }),
                    expected
                );
            }
            assert_eq!(
                check(first),
                Err(Error::DuplicateId {
                    first: 0,
                    repeated: 1
                })
            );
            for id in ["", " ", " two", "one\t"] {
                assert_eq!(
                    check(ExposureScenario { id, ..second }),
                    Err(Error::InvalidId { scenario: 1 })
                );
            }
            assert_eq!(
                check(ExposureScenario {
                    source: " ",
                    ..second
                }),
                Err(Error::MissingSource { scenario: 1 })
            );
            let registered = TracerExposure {
                agent: CellKillAgent::Compound(panacea_core::CompoundId::PubChem(
                    core::num::NonZeroU64::MIN,
                )),
                ..tracers[0]
            };
            let linked = [
                ExposureScenario {
                    course: ExposureCourse {
                        tracers: &[registered],
                        ..course
                    },
                    ..first
                },
                ExposureScenario {
                    course: ExposureCourse {
                        origin: horae::time::Instant::new(Time::from_base(0.)).unwrap(),
                        tracers: &[TracerExposure {
                            source: "independent record",
                            ..registered
                        }],
                        ..course
                    },
                    ..second
                },
            ];
            assert_eq!(ExposureScenario::validate_set(&linked), Ok(()));
            let other = [0., 1.0_f64.next_up()].map(Time::from_base);
            let copy = times;
            for (times, expected) in [
                (&copy[..], Ok(())),
                (&other[..], Err(Error::ClockMismatch { scenario: 1 })),
                (&times[1..], Err(Error::ClockMismatch { scenario: 1 })),
            ] {
                let candidate = ExposureScenario {
                    course: ExposureCourse {
                        offsets: times,
                        ..course
                    },
                    ..second
                };
                assert_eq!(
                    ExposureScenario::validate_set(&[first, candidate]),
                    expected
                );
            }
            let invalid = ExposureCourse {
                offsets: &[times[0], times[0]],
                ..course
            };
            assert_eq!(
                ExposureScenario::validate_set(&[ExposureScenario {
                    course: invalid,
                    ..first
                }]),
                Err(Error::Course {
                    scenario: 0,
                    source: CourseError::UnorderedTime { index: 1 }
                })
            );
            for tracer in [
                TracerExposure {
                    agent: CellKillAgent::Reported("B"),
                    ..tracers[0]
                },
                TracerExposure {
                    source: "another experiment",
                    ..tracers[0]
                },
            ] {
                let bad = ExposureScenario {
                    course: ExposureCourse {
                        tracers: &[tracer],
                        ..course
                    },
                    ..second
                };
                assert_eq!(
                    ExposureScenario::validate_set(&[first, bad]),
                    Err(Error::AgentMismatch {
                        scenario: 1,
                        agent: 0
                    })
                );
            }
        });
    });
}
