#![cfg(feature = "compartment-pk")]

use aequitas::systems::si::quantities::{
    Dimensionless, FirstOrderRateConstant, MolarConcentration, Time, Volume, VolumetricFlowRate,
};
use eunomia::RealField;
use horae::{
    integration::{StepWorkspace, step_into, tableau::Rk4},
    system::ExplicitSystem,
    time::{Instant, StepSize},
};
use panacea_core::pk::{
    brain_exposure::{BrainBarrier, BrainExposure, CompetitiveEfflux, MolarAmountRate},
    metabolite_accounting::{MetaboliteAccounting, STATE_LEN},
    oral_exposure::{OralExposure, OralRates},
};
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

const CASES: &str = include_str!("fixtures/pbpk/cases.tsv");
const TRAJECTORIES: &str = include_str!("fixtures/pbpk/trajectories.tsv");
const GRIDS: [u16; 3] = [8, 16, 32];
const QUARTERS: [u16; 4] = [1, 2, 4, 8];

struct Case<'a> {
    name: &'a str,
    input: [f64; 19],
}

struct Point<'a> {
    case: &'a str,
    grid: u16,
    time: f64,
    expected: [f64; STATE_LEN],
}

fn values<const N: usize>(mut fields: core::str::SplitWhitespace<'_>) -> [f64; N] {
    let numbers = core::array::from_fn(|_| fields.next().unwrap().parse().unwrap());
    assert!(fields.next().is_none());
    numbers
}

fn records() -> (Vec<Case<'static>>, Vec<Point<'static>>) {
    let cases: Vec<_> = CASES
        .lines()
        .skip(1)
        .map(|line| {
            let mut fields = line.split_whitespace();
            Case {
                name: fields.next().unwrap(),
                input: values(fields),
            }
        })
        .collect();
    let points: Vec<_> = TRAJECTORIES
        .lines()
        .skip(1)
        .map(|line| {
            let mut fields = line.split_whitespace();
            Point {
                case: fields.next().unwrap(),
                grid: fields.next().unwrap().parse().unwrap(),
                time: fields.next().unwrap().parse().unwrap(),
                expected: values(fields),
            }
        })
        .collect();
    assert_eq!(cases.len(), 3);
    assert_eq!(
        points.len(),
        cases.len() * (GRIDS.len() + 1) * QUARTERS.len()
    );
    (cases, points)
}

impl Case<'_> {
    fn model<T: RealField>(&self) -> (MetaboliteAccounting<T>, [T; STATE_LEN], [T; 3]) {
        let [
            absorption,
            removal,
            plasma_volume,
            plasma_free,
            brain_volume,
            brain_free,
            permeability,
            capacity,
            half,
            competitor,
            affinity,
            yield_fraction,
            elimination,
            metabolite_volume,
            metabolite_free,
            depot,
            plasma,
            brain,
            metabolite,
        ] = self.input.map(T::from_f64);

        let oral = OralExposure::new(
            OralRates {
                absorption: FirstOrderRateConstant::from_base(absorption),
                elimination: FirstOrderRateConstant::from_base(removal),
            },
            Volume::from_base(plasma_volume),
            Dimensionless::from_base(plasma_free),
        )
        .unwrap();
        let efflux = CompetitiveEfflux::new(
            MolarAmountRate::from_base(capacity),
            MolarConcentration::from_base(half),
            MolarConcentration::from_base(competitor),
            MolarConcentration::from_base(affinity),
        )
        .unwrap();
        let barrier =
            BrainBarrier::new(VolumetricFlowRate::from_base(permeability), Some(efflux)).unwrap();
        let parent = BrainExposure::new(
            oral,
            Volume::from_base(brain_volume),
            Dimensionless::from_base(brain_free),
            barrier,
        )
        .unwrap();
        let model = MetaboliteAccounting::new(
            parent,
            Dimensionless::from_base(yield_fraction),
            FirstOrderRateConstant::from_base(elimination),
            Volume::from_base(metabolite_volume),
            Dimensionless::from_base(metabolite_free),
        )
        .unwrap();
        let zero = T::ZERO;
        (
            model,
            [
                depot, plasma, zero, zero, brain, zero, metabolite, zero, zero,
            ],
            [
                plasma_free / plasma_volume,
                brain_free / brain_volume,
                metabolite_free / metabolite_volume,
            ],
        )
    }
}

fn checkpoints<'a>(points: &'a [Point<'a>], case: &str, grid: u16) -> [&'a Point<'a>; 4] {
    let matching: Vec<_> = points
        .iter()
        .filter(|point| point.case == case && point.grid == grid)
        .collect();
    matching
        .try_into()
        .unwrap_or_else(|_| panic!("missing checkpoints for {case} at grid {grid}"))
}

fn compare<T: RealField>(
    initial_tracer_and_scales: (T, [T; 3]),
    system: &MetaboliteAccounting<T>,
    state: &[T; STATE_LEN],
    end: Instant<T>,
    discrete: &Point<'_>,
    continuous: &Point<'_>,
    tick: u16,
) -> T {
    assert_eq!(*end.as_time().as_base(), T::from_f64(discrete.time));
    assert_eq!(discrete.time, continuous.time);
    // Allow native roundoff in addition to the independently measured
    // discrete error. The fixture-scale envelope is derived in the reference.
    let roundoff = T::from_integer(1024 * i64::from(tick) + 16) * T::EPSILON;
    let (initial_tracer, scales) = initial_tracer_and_scales;
    let report = system.observe(state).unwrap();
    let interpreted = [
        report.parent.oral.depot_amount.into_base(),
        report.parent.oral.plasma_amount.into_base(),
        report.parent.oral.eliminated_amount.into_base(),
        report.parent.oral.unbound_exposure.into_base(),
        report.parent.brain_amount.into_base(),
        report.parent.unbound_exposure.into_base(),
        report.metabolite_amount.into_base(),
        report.eliminated_metabolite.into_base(),
        report.unbound_exposure.into_base(),
    ];
    assert_eq!(interpreted, *state);
    for ((index, scale), concentration) in [1, 4, 6].into_iter().zip(scales).zip([
        report.parent.oral.unbound_plasma,
        report.parent.unbound_brain,
        report.unbound_metabolite,
    ]) {
        // Fixture volume and free-fraction scales are exactly dyadic.
        assert_eq!(concentration.into_base(), interpreted[index] * scale);
    }
    assert!(interpreted.iter().all(|&value| value >= T::ZERO));
    let tracer = interpreted[0]
        + interpreted[1]
        + interpreted[4]
        + interpreted[6]
        + interpreted[7]
        + report.unconverted_parent.into_base();
    assert!((tracer - initial_tracer).abs() <= roundoff);
    let mut maximum = T::ZERO;
    for (index, value) in interpreted.into_iter().enumerate() {
        let target = T::from_f64(discrete.expected[index]);
        let exact = T::from_f64(continuous.expected[index]);
        let error = (value - exact).abs();
        assert!(
            (value - target).abs() <= roundoff,
            "{} grid {} t={} coordinate {index}: {value:?} != {target:?}",
            discrete.case,
            discrete.grid,
            discrete.time
        );
        assert!(error <= (target - exact).abs() + roundoff);
        if error > maximum {
            maximum = error;
        }
    }
    maximum
}

fn trajectory<T: RealField>(case: &Case<'_>, points: &[Point<'_>], grid: u16) -> T {
    let (system, mut state, mut work, step, initial_tracer_and_scales) = info_span!("arrange")
        .in_scope(|| {
            let (system, state, scales) = case.model::<T>();
            let step =
                StepSize::new(Time::from_base(T::ONE / T::from_integer(i64::from(grid)))).unwrap();
            let initial_tracer = state[0] + state[1] + state[4] + state[6];
            (
                system,
                state,
                StepWorkspace::<T, 4>::new(STATE_LEN).unwrap(),
                step,
                (initial_tracer, scales),
            )
        });

    let mut time = Instant::new(Time::from_base(T::ZERO)).unwrap();
    let mut next = [T::NAN; STATE_LEN];
    info_span!("act").in_scope(|| system.evaluate(time, &state, &mut next).unwrap());
    info_span!("assert").in_scope(|| match case.name {
        "unopposed_efflux" => assert!(next[4] < T::ZERO),
        "competitive_efflux" | "coupled_passive" => assert!(next[4] > T::ZERO),
        name => panic!("unqualified case {name}"),
    });

    let discrete = checkpoints(points, case.name, grid);
    let continuous = checkpoints(points, case.name, 0);
    let mut previous_tick = 0;
    let mut maximum = T::ZERO;
    for ((quarter, discrete), continuous) in QUARTERS.into_iter().zip(discrete).zip(continuous) {
        let tick = (grid / 4) * quarter;
        info_span!("act", tick).in_scope(|| {
            for _ in previous_tick..tick {
                time = step_into(&system, Rk4, time, step, &state, &mut next, &mut work)
                    .unwrap()
                    .end();
                core::mem::swap(&mut state, &mut next);
            }
        });
        let error = info_span!("assert", tick).in_scope(|| {
            compare(
                initial_tracer_and_scales,
                &system,
                &state,
                time,
                discrete,
                continuous,
                tick,
            )
        });
        if error > maximum {
            maximum = error;
        }
        previous_tick = tick;
    }
    maximum
}

#[test]
fn public_pbpk_models_match_independent_native_precision_trajectories() {
    trace::traced(|| {
        let (cases, points) = records();
        for case in cases {
            let [coarse, middle, fine] = GRIDS.map(|grid| {
                trajectory::<f32>(&case, &points, grid);
                trajectory::<f64>(&case, &points, grid)
            });
            // Fourth order predicts a factor of 16 per h/2. Require at
            // least eight across the qualified finite grids in binary64.
            assert!(
                middle * 8.0 < coarse && fine * 8.0 < middle,
                "{} refinement errors {coarse:e}, {middle:e}, {fine:e}",
                case.name
            );
        }
    });
}
