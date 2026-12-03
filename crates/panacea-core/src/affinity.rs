use core::borrow::Borrow;
use eunomia::RealField;

use crate::validation::has_text;
use crate::{AssayContext, AssayError, CompoundId, ConcentrationEstimate, EstimateError, TargetId};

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
///
/// The assay can be stored inline or shared by reference across records.
#[derive(Clone, Copy, Debug)]
pub struct Affinity<'a, T: RealField = f64, A = AssayContext<'a, T>> {
    pub measure: Measure,
    pub concentration: ConcentrationEstimate<T>,
    pub compound: CompoundId<'a>,
    pub target: TargetId<'a>,
    pub assay: A,
    pub source: &'a str,
    pub evidence: EvidenceKind,
}

/// The first failed validation check for an affinity observation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AffinityError {
    /// The concentration estimate or uncertainty is invalid.
    Concentration(EstimateError),
    /// The source provenance is empty or whitespace.
    MissingSource,
    /// The assay context is invalid.
    Assay(AssayError),
}

impl<'a, T: RealField, A: Borrow<AssayContext<'a, T>>> Affinity<'a, T, A> {
    /// Replace the assay representation while retaining the other evidence.
    #[must_use]
    #[inline]
    pub fn with_assay<B: Borrow<AssayContext<'a, T>>>(self, assay: B) -> Affinity<'a, T, B> {
        Affinity {
            measure: self.measure,
            concentration: self.concentration,
            compound: self.compound,
            target: self.target,
            assay,
            source: self.source,
            evidence: self.evidence,
        }
    }

    /// Validate the concentration, source and assay.
    ///
    /// # Errors
    /// Returns the first invalid field in that order.
    #[inline]
    pub fn validate(&self) -> Result<(), AffinityError> {
        self.concentration
            .validate()
            .map_err(AffinityError::Concentration)?;
        if !has_text(self.source) {
            return Err(AffinityError::MissingSource);
        }
        self.assay.borrow().validate().map_err(AffinityError::Assay)
    }

    /// Whether the concentration, source and assay meet their value contracts.
    #[must_use]
    #[inline]
    pub fn is_valid(&self) -> bool {
        self.validate().is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AssayConditions, AssayMethod, ProteinId, ProteinTarget, TaxonId};
    use aequitas::systems::si::{quantities::MolarConcentration, units::MicromolePerLiter};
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
            concentration: ConcentrationEstimate::point(MolarConcentration::from_base(T::ONE)),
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
            a.concentration = ConcentrationEstimate::point(MolarConcentration::from_base(value));
            assert!(!a.is_valid());
        }
        a.concentration = ConcentrationEstimate::point(MolarConcentration::from_base(T::ONE));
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
            concentration: ConcentrationEstimate::point(MolarConcentration::from_unit::<
                MicromolePerLiter,
            >(1.0)),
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
            a.concentration = ConcentrationEstimate::point(MolarConcentration::from_base(value));
            assert!(!a.is_valid());
        }
        a.concentration = ConcentrationEstimate::point(MolarConcentration::from_base(1e-3));
        a.source = "";
        assert!(!a.is_valid());
    }
}
