#![cfg(feature = "compartment-pk")]

use aequitas::systems::si::quantities::{Time, Volume, VolumetricFlowRate};
use eunomia::RealField;
use horae::{
    integration::{StepWorkspace, step_into, tableau::Euler},
    system::ExplicitSystem,
    time::{Instant, StepSize},
};
use panacea_core::pk::compartment::{
    BalanceError, Compartment, CompartmentIndex, CompartmentSystem, ConfigurationError,
    SoluteTransfer,
};
use proptest::prelude::*;
use proptest::test_runner::{RngSeed, TestCaseResult};
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

const COMPARTMENTS: usize = 3;
const SPECIES: usize = 2;
const STATE_LENGTH: usize = COMPARTMENTS * SPECIES;

// [species][source][destination], with the last column draining externally.
type Clearances = [[[i64; COMPARTMENTS + 1]; COMPARTMENTS]; SPECIES];

fn volume_weighted_balance<T: RealField>(
    volumes: [i64; COMPARTMENTS],
    concentrations: [[i64; SPECIES]; COMPARTMENTS],
    clearances: &Clearances,
) -> TestCaseResult {
    let (compartments, transfers, state, fluxes) = info_span!("arrange").in_scope(|| {
        let compartments = volumes.map(|volume| Compartment {
            volume: Volume::from_base(T::from_integer(volume)),
            reactions: None,
        });
        let mut transfers = Vec::new();
        for (species, matrix) in clearances.iter().enumerate() {
            for (source, row) in matrix.iter().enumerate() {
                for (destination, &clearance) in row.iter().enumerate() {
                    if destination == source {
                        continue;
                    }
                    let destination = (destination < COMPARTMENTS)
                        .then(|| CompartmentIndex::new(destination).unwrap());
                    transfers.push(SoluteTransfer {
                        source: CompartmentIndex::new(source).unwrap(),
                        destination,
                        species,
                        clearance: VolumetricFlowRate::from_base(T::from_integer(clearance)),
                    });
                }
            }
        }
        let state = std::array::from_fn::<_, STATE_LENGTH, _>(|index| {
            T::from_integer(concentrations[index / SPECIES][index % SPECIES])
        });

        // Construct the oracle in integer amount fluxes. Row sums are all
        // departures; column sums count arrivals, excluding the external sink.
        let fluxes = std::array::from_fn::<_, SPECIES, _>(|species| {
            std::array::from_fn::<_, COMPARTMENTS, _>(|source| {
                clearances[species][source]
                    .map(|clearance| clearance * concentrations[source][species])
            })
        });
        (compartments, transfers, state, fluxes)
    });

    let derivative = info_span!("act").in_scope(|| {
        let model = CompartmentSystem::<T>::new(SPECIES, &compartments, &transfers).unwrap();
        let time = Instant::new(Time::from_base(T::ZERO)).unwrap();
        let mut derivative = [T::NAN; STATE_LENGTH];
        model.evaluate(time, &state, &mut derivative).unwrap();
        derivative
    });

    info_span!("assert").in_scope(|| {
        for (species, matrix) in fluxes.iter().enumerate() {
            let mut total_amount_rate = T::ZERO;
            for (compartment, &volume) in volumes.iter().enumerate() {
                let arrival: i64 = matrix.iter().map(|row| row[compartment]).sum();
                let departure: i64 = matrix[compartment].iter().sum();
                let derivative = derivative[compartment * SPECIES + species];
                let amount_rate = T::from_integer(volume) * derivative;

                // Integer magnitudes stay small and every volume is a power of
                // two, so the concentration and amount checks require equality.
                prop_assert_eq!(amount_rate, T::from_integer(arrival - departure));
                if concentrations[compartment][species] == 0 {
                    prop_assert!(derivative >= T::ZERO);
                }
                total_amount_rate += amount_rate;
            }
            let external_loss: i64 = matrix.iter().map(|row| row[COMPARTMENTS]).sum();
            prop_assert_eq!(total_amount_rate, T::from_integer(-external_loss));
        }
        Ok(())
    })
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 256,
        rng_seed: RngSeed::Fixed(0x504B_0501),
        ..ProptestConfig::default()
    })]

    #[test]
    fn amount_balance_and_empty_compartments_match_in_both_precisions(
        volume_exponents in proptest::array::uniform3(0..=3_u32),
        mut concentrations in proptest::array::uniform3(proptest::array::uniform2(0..=16_i64)),
        empty_compartment in proptest::array::uniform2(0..COMPARTMENTS),
        internal in proptest::array::uniform2(
            proptest::array::uniform3(proptest::array::uniform2(0..=8_i64))),
        external in proptest::array::uniform2(proptest::array::uniform3(0..=8_i64)),
    ) {
        trace::traced(|| -> TestCaseResult {
            let (volumes, closed) = info_span!("arrange").in_scope(|| {
                for (species, compartment) in empty_compartment.into_iter().enumerate() {
                    concentrations[compartment][species] = 0;
                }
                let closed = std::array::from_fn(|species| {
                    std::array::from_fn(|source| {
                        let mut row = [0; COMPARTMENTS + 1];
                        for (offset, clearance) in internal[species][source].into_iter().enumerate() {
                            row[(source + offset + 1) % COMPARTMENTS] = clearance;
                        }
                        row
                    })
                });
                (volume_exponents.map(|exponent| 1_i64 << exponent), closed)
            });
            let mut open = closed;
            for (matrix, drainage) in open.iter_mut().zip(external) {
                for (row, clearance) in matrix.iter_mut().zip(drainage) {
                    row[COMPARTMENTS] = clearance;
                }
            }
            for clearances in [&closed, &open] {
                volume_weighted_balance::<f32>(volumes, concentrations, clearances)?;
                volume_weighted_balance::<f64>(volumes, concentrations, clearances)?;
            }
            Ok(())
        })?;
    }
}

fn positivity_limit<T: RealField>(steps: [T; 3]) {
    let (compartments, transfers, state, time) = info_span!("arrange").in_scope(|| {
        let compartments = [2, 4].map(|volume| Compartment {
            volume: Volume::from_base(T::from_integer(volume)),
            reactions: None,
        });
        let transfers = [SoluteTransfer {
            source: CompartmentIndex::new(0).unwrap(),
            destination: CompartmentIndex::new(1),
            species: 0,
            clearance: VolumetricFlowRate::from_base(T::from_integer(2)),
        }];
        let time = Instant::new(Time::from_base(T::ZERO)).unwrap();
        (compartments, transfers, [T::ONE, T::ZERO], time)
    });
    let model = CompartmentSystem::<T>::new(1, &compartments, &transfers).unwrap();
    let mut workspace = StepWorkspace::<T, 1>::new(state.len()).unwrap();

    let states = info_span!("act").in_scope(|| {
        steps.map(|step| {
            let step = StepSize::new(Time::from_base(step)).unwrap();
            let mut next = [T::NAN; 2];
            let report =
                step_into(&model, Euler, time, step, &state, &mut next, &mut workspace).unwrap();
            (next, report.end())
        })
    });
    let [(below, _), (at, _), (above, end)] = states;
    let mut derivative = [T::NAN; 2];
    let rejected = info_span!("act").in_scope(|| model.evaluate(end, &above, &mut derivative));
    info_span!("assert").in_scope(|| {
        // For Q/V_source = 1/s, Euler's donor coefficient is 1 - h.
        // The two IEEE gaps around 1 differ by a factor of two.
        let two = T::from_integer(2);
        assert_eq!(
            [below[0], at[0], above[0]],
            [T::EPSILON / two, T::ZERO, -T::EPSILON]
        );
        for ((next, end), h) in states.into_iter().zip(steps) {
            assert_eq!(end.as_time().into_base(), h);
            assert_eq!(next[1], h / two);
            assert_eq!(two * next[0] + (two + two) * next[1], two);
        }
        assert_eq!(rejected, Err(BalanceError::Concentration { index: 0 }));
        assert!(derivative.iter().all(|value| value.is_nan()));
    });
}

#[test]
fn forward_euler_reaches_zero_at_the_transfer_limit() {
    trace::traced(|| {
        positivity_limit([1.0_f32.next_down(), 1.0_f32, 1.0_f32.next_up()]);
        positivity_limit([1.0_f64.next_down(), 1.0_f64, 1.0_f64.next_up()]);
    });
}

fn clearance_limit<T: RealField>(smallest: T) {
    let (compartments, transfers, state, time) = info_span!("arrange").in_scope(|| {
        let compartments = [2, 4].map(|volume| Compartment {
            volume: Volume::from_base(T::from_integer(volume)),
            reactions: None,
        });
        let transfers = [-smallest, T::ZERO, smallest].map(|clearance| SoluteTransfer {
            source: CompartmentIndex::new(0).unwrap(),
            destination: CompartmentIndex::new(1),
            species: 0,
            clearance: VolumetricFlowRate::from_base(clearance),
        });
        let time = Instant::new(Time::from_base(T::ZERO)).unwrap();
        (compartments, transfers, [T::from_integer(4), T::ZERO], time)
    });
    let [negative, zero, positive] = transfers.each_ref().map(std::slice::from_ref);
    let (rejected, inactive, active) = info_span!("act").in_scope(|| {
        let rejected = CompartmentSystem::<T>::new(1, &compartments, negative);
        let evaluate = |transfers| {
            let model = CompartmentSystem::<T>::new(1, &compartments, transfers).unwrap();
            let mut derivative = [T::NAN; 2];
            model.evaluate(time, &state, &mut derivative).unwrap();
            derivative
        };
        (rejected, evaluate(zero), evaluate(positive))
    });
    info_span!("assert").in_scope(|| {
        assert!(matches!(
            rejected,
            Err(ConfigurationError::Clearance { transfer: 0 })
        ));
        assert_eq!(inactive, [T::ZERO; 2]);
        // Flux is four smallest subnormals. Division by the two volumes
        // leaves two and one subnormals respectively, both exactly representable.
        assert_eq!(active, [-(smallest + smallest), smallest]);
    });
}

#[test]
fn clearance_changes_at_the_smallest_representable_positive_value() {
    trace::traced(|| {
        clearance_limit(0.0_f32.next_up());
        clearance_limit(0.0_f64.next_up());
    });
}
