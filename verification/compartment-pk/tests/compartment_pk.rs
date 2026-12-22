use aequitas::systems::si::quantities::{Time, Volume, VolumetricFlowRate};
use eunomia::RealField;
use horae::{
    integration::{StepWorkspace, step_into, tableau::Rk4},
    system::ExplicitSystem,
    time::{Instant, StepSize},
};
use panacea_core::pk::compartment::{
    BalanceError, Compartment, CompartmentIndex, CompartmentSystem, SoluteTransfer,
};
use prometheus::{
    FirstOrderConstant, Order, RateConstant, Reactant, ReactionNetwork, SpeciesIndex,
    StoichiometricMatrix,
};
use tracing::info_span;

#[path = "../../../crates/panacea-core/tests/common/trace.rs"]
mod trace;

fn tracer_conversion<T: RealField>() -> ReactionNetwork<T> {
    let stoichiometry =
        StoichiometricMatrix::try_from_entries(2, 1, [(0, 0, -T::ONE), (1, 0, T::ONE)]).unwrap();
    let half = T::ONE / T::from_integer(2);
    let rate = RateConstant::from(FirstOrderConstant::from_base(half));
    ReactionNetwork::new(
        stoichiometry,
        vec![(
            rate,
            vec![Reactant::new(SpeciesIndex::new(0), Order::new(1))],
        )],
    )
    .unwrap()
}

fn coupled_reference<T: RealField>() {
    let two = T::from_integer(2);
    let four = two + two;
    let network = info_span!("arrange").in_scope(tracer_conversion::<T>);
    let compartments = [
        Compartment {
            volume: Volume::from_base(two),
            reactions: Some(&network),
        },
        Compartment {
            volume: Volume::from_base(four),
            reactions: None,
        },
    ];
    let transfers = [SoluteTransfer {
        source: CompartmentIndex::new(0).unwrap(),
        destination: CompartmentIndex::new(1),
        species: 0,
        clearance: VolumetricFlowRate::from_base(T::ONE),
    }];
    let (model, initial, start, step, mut workspace) = info_span!("arrange").in_scope(|| {
        let model = CompartmentSystem::new(2, &compartments, &transfers).unwrap();
        let initial = [four, T::ZERO, T::ZERO, T::ZERO];
        let start = Instant::new(Time::from_base(T::ZERO)).unwrap();
        let step = StepSize::new(Time::from_base(T::ONE / T::from_integer(32))).unwrap();
        let workspace = StepWorkspace::<T, 4>::new(model.state_len()).unwrap();
        (model, initial, start, step, workspace)
    });

    let (derivative, result, end) = info_span!("act").in_scope(|| {
        let mut derivative = [T::NAN; 4];
        model.evaluate(start, &initial, &mut derivative).unwrap();
        let mut result = initial;
        let mut next = [T::ZERO; 4];
        let mut end = start;
        for _ in 0..32 {
            let report =
                step_into(&model, Rk4, end, step, &result, &mut next, &mut workspace).unwrap();
            end = report.end();
            core::mem::swap(&mut result, &mut next);
        }
        (derivative, result, end)
    });
    info_span!("assert").in_scope(|| {
        assert_eq!(model.state_len(), 4);
        assert_eq!(derivative, [-four, two, T::ONE, T::ZERO]);
        assert_eq!(
            two * (derivative[0] + derivative[1]) + four * derivative[2],
            T::ZERO
        );
        assert_eq!(*end.as_time().as_base(), T::ONE);

        // RK4's amplification polynomial matches exp(-h) through degree four.
        // On h=1/32 both maps are contractions, so the per-step Taylor bound
        // h^5/120 accumulates at most linearly. The roundoff allowance covers
        // the stage and accumulation operations over the 32 accepted steps.
        let h = *step.as_time().as_base();
        let truncation = h * h * h * h / T::from_integer(120);
        let roundoff = T::from_integer(1024) * T::EPSILON;
        let tolerance = truncation + roundoff;
        let decay = T::from_f64(0.367_879_441_171_442_33);
        let loss = T::ONE - decay;
        let expected = [four * decay, two * loss, loss, T::ZERO];
        for (actual, reference) in result.into_iter().zip(expected) {
            assert!(actual >= T::ZERO);
            assert!((actual - reference).abs() <= four * tolerance);
        }
        assert_eq!(result[3], T::ZERO);
        let amount = two * (result[0] + result[1]) + four * (result[2] + result[3]);
        assert!((amount - two * four).abs() <= (two * four) * roundoff);
    });
}

#[test]
fn coupled_conversion_and_transfer_follow_the_closed_form() {
    trace::traced(|| {
        coupled_reference::<f32>();
        coupled_reference::<f64>();
    });
}

#[test]
fn provider_dimension_error_retains_compartment_context() {
    trace::traced(|| {
        let network = info_span!("arrange").in_scope(tracer_conversion::<f64>);
        let compartments = [
            Compartment {
                volume: Volume::from_base(1.0),
                reactions: None,
            },
            Compartment {
                volume: Volume::from_base(1.0),
                reactions: Some(&network),
            },
        ];
        let model = CompartmentSystem::new(1, &compartments, &[]).unwrap();
        let start = Instant::new(Time::from_base(0.0)).unwrap();
        let error = info_span!("act").in_scope(|| {
            model
                .evaluate(start, &[1.0, 0.0], &mut [0.0; 2])
                .unwrap_err()
        });
        info_span!("assert").in_scope(|| {
            assert_eq!(
                error,
                BalanceError::Reaction {
                    compartment: 1,
                    error: prometheus::StateDimensionMismatch {
                        n_species: 2,
                        state: 1,
                        output: 1,
                        expected_output: 2,
                    },
                }
            );
        });
    });
}
