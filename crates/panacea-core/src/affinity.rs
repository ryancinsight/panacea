use aequitas::systems::si::quantities::MolarConcentration;
use eunomia::RealField;

use crate::{AssayContext, CompoundId, TargetId};

/// Distinct assay quantities; conversion requires an explicit scientific model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Measure {
    Kd,
    Ki,
    Km,
    Ic50,
    Ec50,
}

/// Evidence category.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidenceKind {
    Measured,
    Derived,
    Predicted,
    Assumed,
}

/// Borrowed source and assay context with a typed molar concentration.
#[derive(Clone, Copy, Debug)]
pub struct Affinity<'a, T: RealField = f64> {
    pub measure: Measure,
    pub concentration: MolarConcentration<T>,
    pub compound: CompoundId<'a>,
    pub target: TargetId<'a>,
    pub assay: AssayContext<'a, T>,
    pub source: &'a str,
    pub evidence: EvidenceKind,
}

impl<T: RealField> Affinity<'_, T> {
    /// Validate the assay, source provenance and positive finite endpoint concentration.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        let concentration = self.concentration.into_base();
        concentration.is_finite()
            && concentration > T::ZERO
            && !self.source.trim().is_empty()
            && self.assay.validate().is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AssayConditions, AssayMethod, ProteinId, ProteinTarget, TaxonId};
    use aequitas::systems::si::units::MicromolePerLiter;
    use core::num::NonZeroU32;

    fn fixture_target() -> TargetId<'static> {
        TargetId::Protein(ProteinTarget {
            protein: ProteinId::new("P12345").expect("valid syntax"),
            taxon: TaxonId(NonZeroU32::new(9606).expect("positive")),
        })
    }

    fn validate_native<T: RealField>() {
        let mut a = Affinity {
            measure: Measure::Ki,
            concentration: MolarConcentration::from_base(T::ONE),
            compound: CompoundId::PubChem(core::num::NonZeroU64::MIN),
            target: fixture_target(),
            assay: AssayContext {
                method: Some(AssayMethod::RadioligandBinding),
                protocol: None,
                conditions: AssayConditions::default(),
            },
            source: "test",
            evidence: EvidenceKind::Assumed,
        };
        assert!(a.is_valid());
        for value in [T::ZERO, -T::ONE, T::NAN, T::INFINITY] {
            a.concentration = MolarConcentration::from_base(value);
            assert!(!a.is_valid());
        }
        a.concentration = MolarConcentration::from_base(T::ONE);
        a.source = " ";
        assert!(!a.is_valid());
    }

    #[test]
    fn native_precisions() {
        validate_native::<f32>();
        validate_native::<f64>();
        assert_eq!(
            core::mem::size_of::<MolarConcentration<f32>>(),
            core::mem::size_of::<f32>()
        );
        assert_eq!(
            core::mem::size_of::<MolarConcentration<f64>>(),
            core::mem::size_of::<f64>()
        );
    }

    #[test]
    fn invalid_concentration_and_missing_source() {
        let mut a: Affinity<'_, f64> = Affinity {
            measure: Measure::Ki,
            concentration: MolarConcentration::from_unit::<MicromolePerLiter>(1.0),
            compound: CompoundId::PubChem(core::num::NonZeroU64::MIN),
            target: fixture_target(),
            assay: AssayContext {
                method: Some(AssayMethod::RadioligandBinding),
                protocol: None,
                conditions: AssayConditions::default(),
            },
            source: "test",
            evidence: EvidenceKind::Assumed,
        };
        assert!(a.is_valid());
        for value in [f64::NAN, f64::INFINITY, 0.0, -1.0] {
            a.concentration = MolarConcentration::from_base(value);
            assert!(!a.is_valid());
        }
        a.concentration = MolarConcentration::from_base(1e-3);
        a.source = "";
        assert!(!a.is_valid());
    }
}
