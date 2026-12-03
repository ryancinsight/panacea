use aequitas::systems::si::quantities::{AmountOfSubstance, Frequency, Time, Volume};
use panacea_core::pk::OneCompartment;

#[test]
fn binary32_preserves_elimination_when_rate_time_rounds_up() {
    let initial = 2.0_f32.powi(70);
    let rate = 3.0 * f32::from_bits(1);
    let dt = 0.25_f32;
    let model = OneCompartment::new(
        AmountOfSubstance::from_base(initial),
        Volume::from_base(1.0),
        Frequency::from_base(rate),
    )
    .unwrap();
    let state = model.at(Time::from_base(dt)).unwrap();
    assert_eq!(state.eliminated.into_base(), (initial * rate) * dt);
}

#[test]
fn binary64_preserves_elimination_when_rate_time_rounds_up() {
    let initial = 2.0_f64.powi(670);
    let rate = 3.0 * f64::from_bits(1);
    let dt = 0.25_f64;
    let model = OneCompartment::new(
        AmountOfSubstance::from_base(initial),
        Volume::from_base(1.0),
        Frequency::from_base(rate),
    )
    .unwrap();
    let state = model.at(Time::from_base(dt)).unwrap();
    assert_eq!(state.eliminated.into_base(), (initial * rate) * dt);
}
