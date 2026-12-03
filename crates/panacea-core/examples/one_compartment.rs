use aequitas::systems::si::quantities::{AmountOfSubstance, Frequency, Time, Volume};
use panacea_core::pk::OneCompartment;

fn main() {
    // Abstract tracer with a one-second half-life. Not a drug or a dosing recommendation.
    let model = OneCompartment::new(
        AmountOfSubstance::from_base(8.0_f64),
        Volume::from_base(4.0),
        Frequency::from_base(std::f64::consts::LN_2),
    )
    .expect("valid analytical fixture");
    for seconds in [0.0, 1.0, 2.0] {
        let point = model
            .at(Time::from_base(seconds))
            .expect("valid elapsed time");
        println!(
            "{seconds:.0} s: {:.3} mol/m^3",
            point.concentration.into_base()
        );
    }
}
