#![cfg(feature = "compartment-pk")]

use aequitas::systems::si::quantities::{Time, Volume, VolumetricFlowRate};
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
