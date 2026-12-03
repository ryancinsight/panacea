use aequitas::systems::si::quantities::MolarConcentration;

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
pub struct Affinity<'a> {
    pub measure: Measure,
    pub concentration: MolarConcentration,
    pub compound: &'a str,
    pub target: &'a str,
    pub species: &'a str,
    pub assay: &'a str,
    pub source: &'a str,
    pub evidence: EvidenceKind,
}

impl Affinity<'_> {
    /// Reject missing provenance and nonphysical concentrations.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.concentration.into_base().is_finite()
            && self.concentration.into_base() > 0.0
            && [
                self.compound,
                self.target,
                self.species,
                self.assay,
                self.source,
            ]
            .iter()
            .all(|s| !s.trim().is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use aequitas::systems::si::units::MicromolePerLiter;

    #[test]
    fn invalid_concentration_and_missing_source() {
        let mut a = Affinity {
            measure: Measure::Ki,
            concentration: MolarConcentration::from_unit::<MicromolePerLiter>(1.0),
            compound: "fixture",
            target: "fixture",
            species: "human",
            assay: "synthetic test",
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
