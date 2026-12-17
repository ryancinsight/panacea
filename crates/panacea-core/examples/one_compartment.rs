use aequitas::systems::si::quantities::{AmountOfSubstance, FirstOrderRateConstant, Time, Volume};
use panacea_core::pk::OneCompartment;

fn main() {
    // Abstract tracer with a one-second half-life. Not a drug or a dosing recommendation.
    let model = OneCompartment::new(
        AmountOfSubstance::from_base(8.0_f64),
        Volume::from_base(4.0),
        FirstOrderRateConstant::from_half_life(Time::from_base(1.0)),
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
