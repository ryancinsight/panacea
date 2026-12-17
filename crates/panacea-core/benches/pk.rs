use std::{hint::black_box, mem::size_of};

use aequitas::systems::si::quantities::{AmountOfSubstance, FirstOrderRateConstant, Time, Volume};
use eunomia::RealField;
use panacea_core::pk::{CompartmentState, OneCompartment};

mod common;
use common::measure;

fn model<T: RealField>(amount: T, rate: T, volume: T) -> OneCompartment<T> {
    OneCompartment::new(
        AmountOfSubstance::from_base(amount),
        Volume::from_base(volume),
        FirstOrderRateConstant::from_base(rate),
    )
    .expect("valid benchmark model")
}

fn evaluate<T: RealField>(label: &str, cases: &[(OneCompartment<T>, T)]) {
    measure::<250_000>(label, cases.len(), || {
        for (model, time) in black_box(cases) {
            let _ = black_box(model.at(Time::from_base(*time)));
        }
    });
}

fn main() {
    evaluate(
        "Ordinary PK evaluation",
        &[
            (model(8.0_f64, 0.5, 4.0), 1.0),
            (model(1.0, 2.0, 4.0), 0.125),
            (model(7.0, 0.0625, 0.5), 4.0),
        ],
    );
    evaluate(
        "Binary64 normal decay with nonexact rate-time products",
        &[
            (model(7.0_f64, 0.7, 3.0), 503.0),
            (model(7.0, 1.1, 3.0), 483.0),
            (model(7.0, 2.3, 3.0), 269.0),
        ],
    );
    evaluate(
        "Binary32 normal decay with nonexact rate-time products",
        &[
            (model(7.0_f32, 0.7, 3.0), 63.0),
            (model(7.0, 1.1, 3.0), 60.0),
            (model(7.0, 2.3, 3.0), 33.0),
        ],
    );
    evaluate(
        "Zero rate or elapsed time",
        &[
            (model(8.0_f64, 0.5, 4.0), 0.0),
            (model(1.0, 2.0, 4.0), -0.0),
            (model(7.0, 0.0, 0.5), 4.0),
        ],
    );
    let quantum = f64::from_bits(1);
    evaluate(
        "Subnormal rate-time evaluation",
        &[
            (model(2.0_f64.powi(670), 3.0 * quantum, 1.0), 0.25),
            (model(1.0, 3.0 * quantum, 1.0), 0.5),
            (model(3.0 * quantum, quantum, 2.0), 1.0),
        ],
    );
    println!(
        "Model / state in bytes: binary32 {} / {}, binary64 {} / {}",
        size_of::<OneCompartment<f32>>(),
        size_of::<CompartmentState<f32>>(),
        size_of::<OneCompartment<f64>>(),
        size_of::<CompartmentState<f64>>()
    );
}
