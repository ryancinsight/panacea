use std::{hint::black_box, mem::size_of};

use aequitas::systems::si::quantities::{Time, Volume, VolumetricFlowRate};
use eunomia::RealField;
use horae::{system::ExplicitSystem, time::Instant};
use panacea_core::pk::compartment::{
    Compartment, CompartmentIndex, CompartmentSystem, SoluteTransfer,
};

mod common;
use common::measure;

const COMPARTMENTS: usize = 32;
const SPECIES: usize = 4;
const DIMENSION: usize = COMPARTMENTS * SPECIES;

fn evaluate<T: RealField>(label: &str) {
    let compartments: [Compartment<'_, T>; COMPARTMENTS] =
        core::array::from_fn(|index| Compartment {
            volume: Volume::from_base(T::from_integer(i64::try_from(index % 4 + 2).unwrap())),
            reactions: None,
        });
    let transfers: [SoluteTransfer<T>; DIMENSION] = core::array::from_fn(|index| {
        let source = index / SPECIES;
        SoluteTransfer {
            source: CompartmentIndex::new(source).unwrap(),
            destination: CompartmentIndex::new((source + 1) % COMPARTMENTS),
            species: index % SPECIES,
            clearance: VolumetricFlowRate::from_base(T::from_integer(2)),
        }
    });
    let state: [T; DIMENSION] =
        core::array::from_fn(|index| T::from_integer(i64::try_from(index % 9 + 1).unwrap()));
    let mut derivative = [T::ZERO; DIMENSION];
    let system = CompartmentSystem::new(SPECIES, &compartments, &transfers).unwrap();
    let start = Instant::new(Time::from_base(T::ZERO)).unwrap();

    measure::<25_000>(label, 1, || {
        black_box(&system)
            .evaluate(start, black_box(&state), black_box(&mut derivative))
            .unwrap();
        black_box(&derivative);
    });
}

fn main() {
    evaluate::<f32>("Binary32 concentration balance, 128 transfers");
    evaluate::<f64>("Binary64 concentration balance, 128 transfers");
    println!(
        "Model / transfer in bytes: binary32 {} / {}, binary64 {} / {}",
        size_of::<CompartmentSystem<'_, f32>>(),
        size_of::<SoluteTransfer<f32>>(),
        size_of::<CompartmentSystem<'_, f64>>(),
        size_of::<SoluteTransfer<f64>>(),
    );
    println!(
        "Optional destination in bytes: compact {} / conventional {}",
        size_of::<Option<CompartmentIndex>>(),
        size_of::<Option<usize>>(),
    );
}
