#![cfg(feature = "compartment-pk")]

use aequitas::systems::si::quantities::{Time, Volume, VolumetricFlowRate};
use eunomia::RealField;
use horae::{system::ExplicitSystem, time::Instant};
use panacea_core::pk::compartment::{
    BalanceError, Compartment, CompartmentIndex, CompartmentSystem, ConfigurationError,
    SoluteTransfer,
};
use tracing::info_span;

#[path = "common/trace.rs"]
mod trace;

fn index(value: usize) -> CompartmentIndex {
    CompartmentIndex::new(value).unwrap()
}

#[test]
fn optional_destination_uses_one_word() {
    trace::traced(|| {
        let positions = info_span!("arrange").in_scope(|| [0, 1, usize::MAX - 1]);
        let mapped = info_span!("act").in_scope(|| positions.map(CompartmentIndex::new));
        info_span!("assert").in_scope(|| {
            assert_eq!(mapped.map(|index| index.unwrap().get()), positions);
            assert_eq!(CompartmentIndex::new(usize::MAX), None);
            assert_eq!(size_of::<Option<CompartmentIndex>>(), size_of::<usize>());
        });
    });
}

#[test]
fn open_clearance_and_extreme_products_preserve_native_results() {
    trace::traced(|| {
        let (flows, cases, start) = info_span!("arrange").in_scope(|| {
            let flows = [SoluteTransfer {
                source: index(0),
                destination: None,
                species: 0,
                clearance: VolumetricFlowRate::from_base(2.0_f64),
            }];
            let cases = [(4.0, 8.0, -1.0), (f64::MAX, f64::MAX, -2.0)];
            let start = Instant::new(Time::from_base(0.0)).unwrap();
            (flows, cases, start)
        });
        for (state, volume, expected) in cases {
            let compartments = [Compartment {
                volume: Volume::from_base(volume),
                reactions: None,
            }];
            let model = CompartmentSystem::<f64>::new(1, &compartments, &flows).unwrap();
            let mut derivative = [f64::NAN];
            info_span!("act").in_scope(|| {
                model.evaluate(start, &[state], &mut derivative).unwrap();
            });
            info_span!("assert").in_scope(|| assert_eq!(derivative, [expected]));
        }

        let tiny = f32::from_bits(1);
        let compartments = [
            Compartment {
                volume: Volume::from_base(tiny),
                reactions: None,
            },
            Compartment {
                volume: Volume::from_base(tiny),
                reactions: None,
            },
        ];
        let flows = [SoluteTransfer {
            source: index(0),
            destination: Some(index(1)),
            species: 0,
            clearance: VolumetricFlowRate::from_base(0.5),
        }];
        let start = Instant::new(Time::from_base(0.0)).unwrap();
        let model = CompartmentSystem::<f32>::new(1, &compartments, &flows).unwrap();
        let mut derivative = [f32::NAN; 2];
        info_span!("act").in_scope(|| {
            model
                .evaluate(start, &[tiny, 0.0], &mut derivative)
                .unwrap();
        });
        info_span!("assert").in_scope(|| assert_eq!(derivative, [-0.5, 0.5]));
    });
}

#[test]
fn validation_rejects_topology_shape_and_unrepresentable_derivatives() {
    trace::traced(|| {
        let (mut compartments, mut flows, start) = info_span!("arrange").in_scope(|| {
            let compartments = [
                Compartment {
                    volume: Volume::from_base(1.0),
                    reactions: None,
                },
                Compartment {
                    volume: Volume::from_base(1.0),
                    reactions: None,
                },
            ];
            let flows = [SoluteTransfer {
                source: index(0),
                destination: Some(index(1)),
                species: 0,
                clearance: VolumetricFlowRate::from_base(2.0),
            }];
            (
                compartments,
                flows,
                Instant::new(Time::from_base(0.0)).unwrap(),
            )
        });
        info_span!("assert").in_scope(|| {
            assert!(matches!(
                CompartmentSystem::<f64>::new(usize::MAX, &compartments, &[]),
                Err(ConfigurationError::StateSizeOverflow)
            ));
            compartments[0].volume = Volume::from_base(0.0);
            assert!(matches!(
                CompartmentSystem::<f64>::new(1, &compartments, &flows),
                Err(ConfigurationError::Volume { compartment: 0 })
            ));
            compartments[0].volume = Volume::from_base(1.0);
            flows[0].species = 1;
            assert!(matches!(
                CompartmentSystem::<f64>::new(1, &compartments, &flows),
                Err(ConfigurationError::TransferSpecies { transfer: 0 })
            ));
            flows[0].species = 0;
            flows[0].destination = Some(index(0));
            assert!(matches!(
                CompartmentSystem::<f64>::new(1, &compartments, &flows),
                Err(ConfigurationError::TransferDestination { transfer: 0 })
            ));
            flows[0].destination = Some(index(1));
            let model = CompartmentSystem::<f64>::new(1, &compartments, &flows).unwrap();
            let mut derivative = [7.0, 9.0];
            assert!(matches!(
                model.evaluate(start, &[1.0], &mut derivative),
                Err(BalanceError::Shape {
                    expected: 2,
                    state: 1,
                    derivative: 2
                })
            ));
            assert!(matches!(
                model.evaluate(start, &[1.0, -1.0], &mut derivative),
                Err(BalanceError::Concentration { index: 1 })
            ));
            assert_eq!(derivative, [7.0, 9.0]);
            assert!(matches!(
                model.evaluate(start, &[f64::MAX, 0.0], &mut derivative),
                Err(BalanceError::Derivative { index: 0 })
            ));
        });
    });
}

#[test]
fn validated_system_derives_state_shape_without_storing_it() {
    trace::traced(|| {
        let compartments = info_span!("arrange").in_scope(|| [0; 3]);
        let (narrow, wide) = info_span!("act").in_scope(|| {
            let narrow = compartments.map(|_| Compartment {
                volume: Volume::from_base(1.0),
                reactions: None,
            });
            let narrow = CompartmentSystem::<f32>::new(5, &narrow, &[]).unwrap();
            let wide = compartments.map(|_| Compartment {
                volume: Volume::from_base(1.0),
                reactions: None,
            });
            let wide = CompartmentSystem::<f64>::new(5, &wide, &[]).unwrap();
            (
                (narrow.state_len(), size_of_val(&narrow)),
                (wide.state_len(), size_of_val(&wide)),
            )
        });
        info_span!("assert").in_scope(|| {
            let budget = 2 * size_of::<&[()]>() + size_of::<usize>();
            assert_eq!(narrow, (15, budget));
            assert_eq!(wide, (15, budget));
        });
    });
}

#[test]
fn internal_and_external_clearances_route_to_the_correct_species() {
    fn verify<T: RealField>() {
        let (compartments, transfers, state, start) = info_span!("arrange").in_scope(|| {
            let compartments = [2, 4].map(|volume| Compartment {
                volume: Volume::from_base(T::from_integer(volume)),
                reactions: None,
            });
            let transfers = [
                SoluteTransfer {
                    source: index(0),
                    destination: Some(index(1)),
                    species: 1,
                    clearance: VolumetricFlowRate::from_base(T::ONE),
                },
                SoluteTransfer {
                    source: index(1),
                    destination: Some(index(0)),
                    species: 0,
                    clearance: VolumetricFlowRate::from_base(T::from_integer(2)),
                },
                SoluteTransfer {
                    source: index(0),
                    destination: None,
                    species: 0,
                    clearance: VolumetricFlowRate::from_base(T::ONE / T::from_integer(2)),
                },
            ];
            let state = [8, 4, 2, 6].map(T::from_integer);
            let start = Instant::new(Time::from_base(T::ZERO)).ok().unwrap();
            (compartments, transfers, state, start)
        });
        let derivative = info_span!("act").in_scope(|| {
            let system = CompartmentSystem::<T>::new(2, &compartments, &transfers).unwrap();
            let mut derivative = state;
            system.evaluate(start, &state, &mut derivative).unwrap();
            derivative
        });
        info_span!("assert").in_scope(|| {
            // Internal amount fluxes cancel after multiplying by volume.
            // The external clearance removes 0.5 * 8 from species zero.
            assert!(derivative == [0, -2, -1, 1].map(T::from_integer));
            let amount_rate = |species| {
                derivative[species] * T::from_integer(2)
                    + derivative[species + 2] * T::from_integer(4)
            };
            assert!(amount_rate(0) == T::from_integer(-4));
            assert!(amount_rate(1) == T::ZERO);
        });
    }

    trace::traced(|| {
        verify::<f32>();
        verify::<f64>();
    });
}

#[test]
fn block_validation_reports_the_first_invalid_position() {
    trace::traced(|| {
        const SPECIES: usize = 19;
        let (compartments, transfers, start) = info_span!("arrange").in_scope(|| {
            let compartments = [Compartment {
                volume: Volume::from_base(1.0),
                reactions: None,
            }];
            let transfers = [17, 11].map(|species| SoluteTransfer {
                source: index(0),
                destination: None,
                species,
                clearance: VolumetricFlowRate::from_base(2.0),
            });
            let start = Instant::new(Time::from_base(0.0)).unwrap();
            (compartments, transfers, start)
        });
        let model = CompartmentSystem::<f64>::new(SPECIES, &compartments, &transfers).unwrap();
        for index in [0, 7, 8, 15, 16, 18] {
            let mut state = [1.0; SPECIES];
            state[index] = -1.0;
            state[SPECIES - 1] = f64::NAN;
            let mut derivative = [3.0; SPECIES];
            let result = info_span!("act", index)
                .in_scope(|| model.evaluate(start, &state, &mut derivative));
            info_span!("assert", index).in_scope(|| {
                assert!(matches!(
                    result,
                    Err(BalanceError::Concentration { index: first }) if first == index
                ));
                assert_eq!(derivative, [3.0; SPECIES]);
            });
        }
        let mut state = [1.0; SPECIES];
        state[11] = f64::MAX;
        state[17] = f64::MAX;
        let mut derivative = [3.0; SPECIES];
        let result = info_span!("act").in_scope(|| model.evaluate(start, &state, &mut derivative));
        info_span!("assert").in_scope(|| {
            assert!(matches!(
                result,
                Err(BalanceError::Derivative { index: 11 })
            ));
            assert_eq!(derivative[11], f64::NEG_INFINITY);
            assert_eq!(derivative[17], f64::NEG_INFINITY);
        });
    });
}
