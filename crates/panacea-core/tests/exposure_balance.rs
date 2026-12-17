#![cfg(feature = "compartment-pk")]

use aequitas::systems::si::quantities::{
    AmountOfSubstance, Dimensionless, FirstOrderRateConstant, MolarConcentration, Time, Volume,
    VolumetricFlowRate,
};
use eunomia::RealField;
use horae::{
    integration::{StepWorkspace, step_into, tableau::Euler},
    time::{Instant, StepSize},
};
use panacea_core::pk::{
    brain_exposure::{BrainBarrier, BrainExposure, CompetitiveEfflux, MolarAmountRate},
    metabolite_accounting::{MetaboliteAccounting, STATE_LEN},
    oral_exposure::{MolarExposure, OralExposure, OralRates},
};
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

fn initial<T: RealField>() -> [T; STATE_LEN] {
    [2, 8, 3, 5, 6, 7, 4, 2, 9].map(T::from_integer)
}

fn model<T: RealField>(
    [parent_removal, metabolite_removal]: [T; 2],
    yield_fraction: T,
    unbound: [T; 3],
    barrier: BrainBarrier<T>,
) -> MetaboliteAccounting<T> {
    let [plasma, brain, metabolite] = unbound.map(Dimensionless::from_base);
    let two = Volume::from_base(T::from_integer(2));
    let oral = OralExposure::new(
        OralRates {
            absorption: FirstOrderRateConstant::from_base(T::ZERO),
            elimination: FirstOrderRateConstant::from_base(parent_removal),
        },
        two,
        plasma,
    )
    .unwrap();
    let parent = BrainExposure::new(oral, Volume::from_base(T::ONE), brain, barrier).unwrap();
    MetaboliteAccounting::new(
        parent,
        Dimensionless::from_base(yield_fraction),
        FirstOrderRateConstant::from_base(metabolite_removal),
        two,
        metabolite,
    )
    .unwrap()
}

fn advance<T: RealField>(
    model: &MetaboliteAccounting<T>,
    start: Instant<T>,
    seconds: T,
    current: &[T; STATE_LEN],
    workspace: &mut StepWorkspace<T, 1>,
) -> (Instant<T>, [T; STATE_LEN]) {
    let mut next = [T::NAN; STATE_LEN];
    let report = step_into(
        model,
        Euler,
        start,
        StepSize::new(Time::from_base(seconds)).unwrap(),
        current,
        &mut next,
        workspace,
    )
    .unwrap();
    (report.end(), next)
}

fn assert_observation<T: RealField>(
    model: &MetaboliteAccounting<T>,
    state: &[T; STATE_LEN],
    free: [T; 3],
    yield_fraction: T,
) -> T {
    let view = model.observe(state).unwrap();
    let [d, p, r, up, b, ub, m, w, um] = *state;
    assert_eq!(
        view.parent.oral.depot_amount,
        AmountOfSubstance::from_base(d)
    );
    assert_eq!(
        view.parent.oral.plasma_amount,
        AmountOfSubstance::from_base(p)
    );
    assert_eq!(
        view.parent.oral.eliminated_amount,
        AmountOfSubstance::from_base(r)
    );
    assert_eq!(view.parent.brain_amount, AmountOfSubstance::from_base(b));
    assert_eq!(view.metabolite_amount, AmountOfSubstance::from_base(m));
    assert_eq!(view.eliminated_metabolite, AmountOfSubstance::from_base(w));
    let unconverted = view.unconverted_parent.into_base();
    assert_eq!(unconverted, (T::ONE - yield_fraction) * r);
    assert_eq!(
        [
            view.parent.oral.unbound_plasma,
            view.parent.unbound_brain,
            view.unbound_metabolite
        ],
        free.map(MolarConcentration::from_base)
    );
    assert_eq!(
        [
            view.parent.oral.unbound_exposure,
            view.parent.unbound_exposure,
            view.unbound_exposure
        ],
        [up, ub, um].map(MolarExposure::from_base)
    );
    d + p + b + unconverted + m + w
}

fn stationary_exposure<T: RealField>(fully_bound: bool) {
    let (zero, one, two, four) = (T::ZERO, T::ONE, T::from_integer(2), T::from_integer(4));
    let h = one / four;
    let yield_fraction = one / two;
    let (model, start, origin, concentration) = info_span!("arrange").in_scope(|| {
        let (barrier, fractions, concentration) = if fully_bound {
            let efflux = CompetitiveEfflux::new(
                MolarAmountRate::from_base(two),
                MolarConcentration::from_base(one),
                MolarConcentration::from_base(two),
                MolarConcentration::from_base(one),
            )
            .unwrap();
            (
                BrainBarrier::new(VolumetricFlowRate::from_base(two), Some(efflux)).unwrap(),
                [zero; 3],
                [zero; 3],
            )
        } else {
            (
                BrainBarrier::new(VolumetricFlowRate::from_base(zero), None).unwrap(),
                [one / two, one / two, h],
                [two, T::from_integer(3), one / two],
            )
        };
        (
            model([zero; 2], yield_fraction, fractions, barrier),
            Instant::new(Time::from_base(two)).unwrap(),
            initial(),
            concentration,
        )
    });
    let (checkpoint, replay, whole) = info_span!("act").in_scope(|| {
        let mut workspace = StepWorkspace::new(STATE_LEN).unwrap();
        let checkpoint = advance(&model, start, h, &origin, &mut workspace);
        let mut replay = checkpoint;
        let mut resumed = StepWorkspace::new(STATE_LEN).unwrap();
        for _ in 1..4 {
            replay = advance(&model, replay.0, h, &replay.1, &mut resumed);
        }
        let whole = advance(&model, start, one, &origin, &mut workspace);
        (checkpoint, replay, whole)
    });
    info_span!("assert").in_scope(|| {
        let at = |dt| {
            let mut expected = origin;
            for (index, free) in [3, 5, 8].into_iter().zip(concentration) {
                expected[index] += free * dt;
            }
            expected
        };
        assert_eq!(*checkpoint.0.as_time(), Time::from_base(two + h));
        assert_eq!(checkpoint.1, at(h));
        assert_eq!(*whole.0.as_time(), Time::from_base(two + one));
        assert_eq!(whole.1, at(one));
        assert_eq!(replay, whole);
        let balance = assert_observation(&model, &origin, concentration, yield_fraction);
        assert_eq!(
            assert_observation(&model, &replay.1, concentration, yield_fraction),
            balance
        );
    });
}

fn geometric_power<T: RealField>(ratio: T, n: usize) -> T {
    (0..n).fold(T::ONE, |power, _| power * ratio)
}

fn routing_limits<T: RealField>() {
    let (zero, one, two, four) = (T::ZERO, T::ONE, T::from_integer(2), T::from_integer(4));
    let h = one / four;
    let half = one / two;
    let eight = two * four;
    let start = Instant::new(Time::from_base(two)).unwrap();
    let a = one - h * half;
    for (yield_fraction, removal) in [(zero, h), (half, h), (one, h), (half, zero)] {
        let (model, mut current, mut workspace) = info_span!("arrange").in_scope(|| {
            (
                model(
                    [half, removal],
                    yield_fraction,
                    [half, half, h],
                    BrainBarrier::new(VolumetricFlowRate::from_base(zero), None).unwrap(),
                ),
                (start, initial()),
                StepWorkspace::new(STATE_LEN).unwrap(),
            )
        });
        let [d0, p0, r0, up0, b0, ub0, m0, w0, um0] = current.1;
        let ledger = d0 + p0 + b0 + (one - yield_fraction) * r0 + m0 + w0;
        let b = one - h * removal;
        let metabolite_at = |n| {
            let bn = geometric_power(b, n);
            // The first step removes one mole. Summing the geometric
            // convolution gives the formed contribution at later steps.
            m0 * bn + yield_fraction * ((bn - geometric_power(a, n)) / (b - a))
        };
        for n in 1..=4 {
            let previous = current.1;
            current = info_span!("act", step = n)
                .in_scope(|| advance(&model, current.0, h, &previous, &mut workspace));
            info_span!("assert", step = n).in_scope(|| {
                let elapsed = h * T::from_integer(n.try_into().unwrap());
                let p = p0 * geometric_power(a, n);
                let removed = p0 - p;
                let m = metabolite_at(n);
                let w = w0 + m0 + yield_fraction * removed - m;
                let um = um0
                    + if removal == zero {
                        (0..n).fold(zero, |sum, j| sum + metabolite_at(j)) * (h / eight)
                    } else {
                        (w - w0) * half
                    };
                let expected = [
                    d0,
                    p,
                    r0 + removed,
                    up0 + removed * half,
                    b0,
                    ub0 + elapsed * b0 * half,
                    m,
                    w,
                    um,
                ];
                assert_eq!(*current.0.as_time(), Time::from_base(two + elapsed));
                assert_eq!(current.1, expected);
                assert_eq!(
                    assert_observation(
                        &model,
                        &current.1,
                        [p * h, b0 * half, m / eight],
                        yield_fraction
                    ),
                    ledger
                );
                for index in [2, 3, 5, 7, 8] {
                    assert!(current.1[index] >= previous[index]);
                }
                assert!(current.1.into_iter().all(|value| value >= zero));
            });
        }
    }
}

#[test]
fn closed_and_fully_bound_pools_preserve_exposure_history_across_restart() {
    trace::traced(|| {
        for fully_bound in [false, true] {
            stationary_exposure::<f32>(fully_bound);
            stationary_exposure::<f64>(fully_bound);
        }
    });
}

#[test]
fn fixed_yield_and_clearance_limits_match_the_discrete_balance() {
    trace::traced(|| {
        routing_limits::<f32>();
        routing_limits::<f64>();
    });
}
