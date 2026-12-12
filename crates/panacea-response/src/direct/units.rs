//! The only quantity bridge between the registry and provider Aequitas.
use aequitas::systems::si::{
    self as input,
    quantities::{Dimensionless, MolarConcentration},
};
use eunomia::RealField;
use provider_units::systems::si::{self as output, quantities as provider};

// A base-scalar transfer preserves meaning only while both versions
// identify mol/m³ and unity as the respective unit-scale quantities.
const _: () = {
    assert!(
        <input::units::MolePerCubicMeter as aequitas::unit::LinearUnit<
            input::dimensions::MolarConcentration,
        >>::SCALE
            == 1.
    );
    assert!(
        <output::units::MolePerCubicMeter as provider_units::unit::LinearUnit<
            output::dimensions::MolarConcentration,
        >>::SCALE
            == 1.
    );
    assert!(
        <input::units::One as aequitas::unit::LinearUnit<input::dimensions::Dimensionless>>::SCALE
            == 1.
    );
    assert!(
        <output::units::One as provider_units::unit::LinearUnit<
            output::dimensions::Dimensionless,
        >>::SCALE
            == 1.
    );
};

#[inline]
pub(super) fn concentration<T: RealField>(
    value: MolarConcentration<T>,
) -> provider::MolarConcentration<T> {
    provider::MolarConcentration::from_base(value.into_base())
}

#[inline]
pub(super) fn slope<T: RealField>(value: Dimensionless<T>) -> provider::Dimensionless<T> {
    provider::Dimensionless::from_base(value.into_base())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracing::info_span;
    fn transfer<T: RealField + eunomia::UnitScalar>() {
        let (amount, h) = info_span!("arrange").in_scope(|| (T::from_f64(2.75), T::from_f64(1.25)));
        let (c, s) = info_span!("act").in_scope(|| {
            (
                concentration(MolarConcentration::from_unit::<
                    input::units::MicromolePerLiter,
                >(amount)),
                slope(Dimensionless::from_base(h)),
            )
        });
        info_span!("assert").in_scope(|| {
            assert_eq!(
                c,
                provider::MolarConcentration::from_unit::<output::units::MicromolePerLiter>(amount)
            );
            assert_eq!(s.into_base(), h);
        });
    }
    #[test]
    fn scaled_concentrations_and_hill_slopes_preserve_native_values() {
        crate::trace::traced(|| {
            transfer::<f32>();
            transfer::<f64>();
        });
    }
}
