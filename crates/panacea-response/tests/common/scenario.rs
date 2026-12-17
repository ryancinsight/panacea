use aequitas::systems::si::quantities::{AmountOfSubstance, FirstOrderRateConstant, Time, Volume};
use eunomia::RealField;
use panacea_core::{
    EvidenceKind,
    pd::{CellKillAgent, ExposureCourse, ExposureScenario, TracerExposure},
    pk::OneCompartment,
};

pub(super) fn pk<T: RealField>(initial: T, rate: T) -> OneCompartment<T> {
    OneCompartment::new(
        AmountOfSubstance::from_base(initial),
        Volume::from_base(T::ONE),
        FirstOrderRateConstant::from_base(rate),
    )
    .unwrap()
}
pub(super) fn tracer<'a, T: RealField>(
    name: &'static str,
    model: &'a OneCompartment<T>,
) -> TracerExposure<'a, 'static, T> {
    TracerExposure {
        agent: CellKillAgent::Reported(name),
        model,
        source: "Integer odds reference",
        evidence: EvidenceKind::Assumed,
    }
}
pub(super) fn scenario<'a, T: RealField, const N: usize>(
    id: &'static str,
    tracers: &'a [TracerExposure<'a, 'static, T>; N],
    times: &'a [Time<T>],
) -> ExposureScenario<'a, 'static, T, N> {
    ExposureScenario {
        id,
        source: "joint model choices",
        evidence: EvidenceKind::Assumed,
        course: ExposureCourse {
            origin: horae::time::Instant::new(Time::from_base(T::ZERO)).unwrap(),
            tracers,
            offsets: times,
        },
    }
}
