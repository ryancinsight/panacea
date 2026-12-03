//! Pharmacological evidence contracts.
#![no_std]
#![forbid(unsafe_code)]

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

/// Borrowed source and assay context for a concentration in mol/L.
#[derive(Clone, Copy, Debug)]
pub struct Affinity<'a> {
    pub measure: Measure,
    pub mol_per_litre: f64,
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
        self.mol_per_litre.is_finite()
            && self.mol_per_litre > 0.0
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

    #[test]
    fn invalid_concentration_and_missing_source() {
        let mut a = Affinity {
            measure: Measure::Ki,
            mol_per_litre: 1e-6,
            compound: "fixture",
            target: "fixture",
            species: "human",
            assay: "synthetic test",
            source: "test",
            evidence: EvidenceKind::Assumed,
        };
        assert!(a.is_valid());
        for value in [f64::NAN, f64::INFINITY, 0.0, -1.0] {
            a.mol_per_litre = value;
            assert!(!a.is_valid());
        }
        a.mol_per_litre = 1e-6;
        a.source = "";
        assert!(!a.is_valid());
    }
}
