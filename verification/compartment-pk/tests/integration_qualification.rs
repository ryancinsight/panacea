use aequitas::systems::si::quantities::{Time, Volume, VolumetricFlowRate};
use eunomia::RealField;
use horae::{
    integration::{
        BackwardEuler, ImplicitStepError, ImplicitWorkspace, ResidualTolerance, StepWorkspace,
        step_implicit_into, step_into, tableau::Rk4,
    },
    system::{ExplicitSystem, ImplicitSystem},
    time::{Instant, StepSize},
};
use panacea_core::pk::compartment::{
    BalanceError, Compartment, CompartmentIndex, CompartmentSystem, SoluteTransfer,
};
use tracing::info_span;

#[path = "../../../crates/panacea-core/tests/common/trace.rs"]
mod trace;

fn two_compartments<T: RealField>(
    clearance: i64,
) -> ([Compartment<'static, T>; 2], [SoluteTransfer<T>; 2]) {
    let compartments = [2, 4].map(|v| Compartment {
        volume: Volume::from_base(T::from_integer(v)),
        reactions: None,
    });
    let transfers = std::array::from_fn(|source| SoluteTransfer {
        source: CompartmentIndex::new(source).unwrap(),
        destination: CompartmentIndex::new(1 - source),
        species: 0,
        clearance: VolumetricFlowRate::from_base(T::from_integer(clearance)),
    });
    (compartments, transfers)
}

fn concentration<T: RealField>(amplitude: T) -> [T; 2] {
    let mean = T::from_integer(4);
    [mean + amplitude, mean - amplitude / T::from_integer(2)]
}

fn assert_within<T: RealField>(actual: T, expected: T, bound: T) {
    assert!(
        (actual - expected).abs() <= bound,
        "{actual:?} differs from {expected:?} by more than {bound:?}"
    );
}

fn rk4_refinement<T: RealField>() {
    let (compartments, transfers) = info_span!("arrange").in_scope(|| two_compartments::<T>(4));
    let system = CompartmentSystem::new(1, &compartments, &transfers).unwrap();
    let initial = concentration(T::ONE);
    let mut workspace = StepWorkspace::<T, 4>::new(initial.len()).unwrap();
    let trajectories = info_span!("act").in_scope(|| {
        [2, 4, 8].map(|steps| {
            let h = T::ONE / T::from_integer(steps);
            let step = StepSize::new(Time::from_base(h)).unwrap();
            let mut time = Instant::new(Time::from_base(T::ZERO)).unwrap();
            let mut state = initial;
            let mut next = [T::NAN; 2];
            for _ in 0..steps {
                let report =
                    step_into(&system, Rk4, time, step, &state, &mut next, &mut workspace).unwrap();
                time = report.end();
                std::mem::swap(&mut state, &mut next);
            }
            (steps, time, state)
        })
    });

    info_span!("assert").in_scope(|| {
        // The nonconstant mode has eigenvalue -3/s. The references are
        // R(-3/n)^n evaluated as exact rationals, with R the RK4 polynomial.
        let exact = concentration(T::from_f64(0.049_787_068_367_863_944));
        let reference_amplitudes = [
            0.074_768_066_406_25,
            0.050_530_908_952_225_67,
            0.049_820_767_650_692_84,
        ];
        let errors = std::array::from_fn::<_, 3, _>(|index| {
            let (steps, time, state) = trajectories[index];
            assert_eq!(*time.as_time().as_base(), T::ONE);
            let discrete = concentration(T::from_f64(reference_amplitudes[index]));
            let bound = T::from_integer(24 * steps + 4) * T::EPSILON;
            for (value, reference) in state.into_iter().zip(discrete) {
                assert_within(value, reference, bound);
            }
            (state[0] - exact[0]).abs()
        });
        // The analytic ratios on this grid exceed 16; refinement tends
        // to the fourth-order limit of 16 as the step goes to zero.
        let sixteen = T::from_integer(16);
        assert!(errors[0] > sixteen * errors[1], "{errors:?}");
        assert!(errors[1] > sixteen * errors[2], "{errors:?}");
        assert!(errors[2] > T::ZERO);
    });
}

// For this linear, time-independent fixture, evaluating the real transport
// system on each coordinate vector returns the corresponding Jacobian column.
// The test adapter only supplies this Horae contract; it delegates all rates.
struct LinearTransport<'a, T: RealField>(&'a CompartmentSystem<'a, T>);

impl<T: RealField> ExplicitSystem<T> for LinearTransport<'_, T> {
    type Error = BalanceError;

    fn evaluate(
        &self,
        time: Instant<T>,
        state: &[T],
        derivative: &mut [T],
    ) -> Result<(), Self::Error> {
        self.0.evaluate(time, state, derivative)
    }
}

impl<T: RealField> ImplicitSystem<T> for LinearTransport<'_, T> {
    fn jacobian(
        &self,
        time: Instant<T>,
        state: &[T],
        jacobian: &mut [T],
    ) -> Result<(), Self::Error> {
        if state.len() != 2 || jacobian.len() != 4 {
            return Err(BalanceError::Shape {
                expected: 2,
                state: state.len(),
                derivative: jacobian.len(),
            });
        }
        for column in 0..2 {
            let mut basis = [T::ZERO; 2];
            basis[column] = T::ONE;
            let mut rate = [T::NAN; 2];
            self.0.evaluate(time, &basis, &mut rate)?;
            jacobian[column] = rate[0];
            jacobian[2 + column] = rate[1];
        }
        Ok(())
    }
}

fn backward_euler_stiff_mode<T: RealField>() {
    let (compartments, transfers) = info_span!("arrange").in_scope(|| two_compartments::<T>(16));
    let model = CompartmentSystem::new(1, &compartments, &transfers).unwrap();
    let system = LinearTransport(&model);
    let mut workspace = ImplicitWorkspace::new(2).unwrap();
    let start = Instant::new(Time::from_base(T::ZERO)).unwrap();
    let amplitude = T::ONE / T::from_integer(32);
    let initial = concentration(amplitude);
    let tolerance = T::from_integer(16) * T::EPSILON;
    let cases = [
        (4, 0.049_787_068_367_863_944, 1.375),
        (2, 0.002_478_752_176_666_358_5, 31.0),
    ];
    let mut explicit_workspace = StepWorkspace::<T, 4>::new(2).unwrap();
    for (denominator, exact_decay, explicit_gain) in cases {
        let h = T::ONE / T::from_integer(denominator);
        let step = StepSize::new(Time::from_base(h)).unwrap();
        let (state, explicit, end) = info_span!("act").in_scope(|| {
            let mut state = [T::NAN; 2];
            let report = step_implicit_into(
                &system,
                BackwardEuler,
                start,
                step,
                &initial,
                &mut state,
                &mut workspace,
                ResidualTolerance::absolute(tolerance),
            )
            .unwrap();
            let mut explicit = [T::NAN; 2];
            let explicit_report = step_into(
                &model,
                Rk4,
                start,
                step,
                &initial,
                &mut explicit,
                &mut explicit_workspace,
            )
            .unwrap();
            assert_eq!(report.end(), explicit_report.end());
            (state, explicit, report.end())
        });

        info_span!("assert").in_scope(|| {
            assert_eq!(*end.as_time().as_base(), h);
            let gain = (T::ONE + T::from_integer(12) * h).recip();
            let discrete = concentration(gain * amplitude);
            let exact = concentration(T::from_f64(exact_decay) * amplitude);

            // Independent physical flux balance at the implicit endpoint.
            // The inverse of I-hA is positive with row sums one. It converts
            // the residual infinity norm directly into a state error bound.
            let difference = state[0] - state[1];
            let outgoing = T::from_integer(8) * h * difference;
            let incoming = T::from_integer(4) * h * difference;
            let residual = [
                (state[0] - initial[0]) + outgoing,
                (state[1] - initial[1]) - incoming,
            ];
            let reference_rounding = T::from_integer(4) * T::EPSILON;
            for (i, value) in state.into_iter().enumerate() {
                assert!(residual[i].abs() <= tolerance, "{residual:?}");
                assert_within(value, discrete[i], tolerance + reference_rounding);
                assert_within(
                    value,
                    exact[i],
                    (discrete[i] - exact[i]).abs() + tolerance + reference_rounding,
                );
            }
            // The modal RK4 gains at hλ=3 and 6 are 11/8 and 31.
            // Both amplify a decaying mode while backward Euler contracts it.
            let expected_explicit = concentration(T::from_f64(explicit_gain) * amplitude);
            for (value, expected) in explicit.into_iter().zip(expected_explicit) {
                assert_within(value, expected, tolerance);
            }
            assert!(explicit[0] > initial[0]);
            assert!(state[0] > T::from_integer(4) && state[0] < initial[0]);
            assert!(state[1] > initial[1] && state[1] < T::from_integer(4));
        });
    }

    let rejected = info_span!("act").in_scope(|| {
        // hλ=6 and amplitude=1 produce a negative explicit predictor.
        let step = StepSize::new(Time::from_base(T::ONE / T::from_integer(2))).unwrap();
        step_implicit_into(
            &system,
            BackwardEuler,
            start,
            step,
            &concentration(T::ONE),
            &mut [T::NAN; 2],
            &mut workspace,
            ResidualTolerance::absolute(tolerance),
        )
    });
    info_span!("assert").in_scope(|| {
        assert!(matches!(
            rejected,
            Err(ImplicitStepError::System(BalanceError::Concentration {
                index: 0
            }))
        ));
    });
}

#[test]
fn classical_runge_kutta_refines_against_the_closed_form() {
    trace::traced(|| {
        rk4_refinement::<f32>();
        rk4_refinement::<f64>();
    });
}

#[test]
fn backward_euler_bounds_stiff_transport_error() {
    trace::traced(|| {
        backward_euler_stiff_mode::<f32>();
        backward_euler_stiff_mode::<f64>();
    });
}
