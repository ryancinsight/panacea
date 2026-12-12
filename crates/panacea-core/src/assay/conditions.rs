use aequitas::systems::si::quantities::{
    ElectricPotential, MolarConcentration, ThermodynamicTemperature, Time,
};
use eunomia::RealField;

use crate::validation::{finite_nonnegative, has_text};
use crate::{CompoundId, TaxonId};

use super::{AssayError, Ph};

/// Identified assay reagent and its reported concentration, when available.
#[derive(Clone, Copy, Debug)]
pub struct AssayReagent<'a, T: RealField> {
    /// Reagent identity in its source registry.
    pub compound: CompoundId<'a>,
    /// Explicit zero records a reported zero. Absence records unknown concentration.
    pub concentration: Option<MolarConcentration<T>>,
}

/// Source-reported conformation of the assayed protein.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProteinConformation<'a> {
    /// Transporter open toward the intracellular side.
    InwardFacing,
    /// Transporter open toward the extracellular side.
    OutwardFacing,
    /// Transporter occluded on both sides.
    Occluded,
    /// Source-reported conformation outside the named categories.
    Reported(&'a str),
}

/// Reported kinetic classification of inhibition.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InhibitionMode {
    /// Competitive inhibition.
    Competitive,
    /// Uncompetitive inhibition.
    Uncompetitive,
    /// Pure noncompetitive inhibition.
    Noncompetitive,
    /// Mixed inhibition.
    Mixed,
}

/// Reported binding-site relationship to the orthosteric site.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindingSite {
    /// Binding at the orthosteric site.
    Orthosteric,
    /// Binding at a distinct site with an allosteric effect.
    Allosteric,
}

/// Conditions reported for a single observation.
///
/// Absent values and empty reagent slices preserve missing information.
/// A reported inhibitor concentration is an assay input, independent of the
/// affinity endpoint recorded by the observation.
///
/// The quantity type prevents an incubation duration from being supplied as a
/// temperature.
///
/// ```compile_fail
/// use aequitas::systems::si::quantities::Time;
/// use panacea_core::AssayConditions;
///
/// let conditions = AssayConditions {
///     temperature: Some(Time::from_base(90.0_f64)),
///     ..AssayConditions::default()
/// };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct AssayConditions<'a, T: RealField> {
    /// Absolute thermodynamic temperature in the Aequitas SI representation.
    pub temperature: Option<ThermodynamicTemperature<T>>,
    /// Reported pH of the assay medium.
    pub ph: Option<Ph<T>>,
    /// Substrates reported by the source, in source order.
    pub substrates: &'a [AssayReagent<'a, T>],
    /// Inhibitors reported by the source, in source order.
    pub inhibitors: &'a [AssayReagent<'a, T>],
    /// Duration of the reported incubation.
    pub incubation_duration: Option<Time<T>>,
    /// Intracellular minus extracellular electric potential.
    pub membrane_potential: Option<ElectricPotential<T>>,
    /// Expression host taxon, independent of the assayed target's taxon.
    pub expression_host: Option<TaxonId>,
    /// Reported protein conformation.
    pub conformation: Option<ProteinConformation<'a>>,
    /// Reported kinetic inhibition mode.
    pub inhibition_mode: Option<InhibitionMode>,
    /// Reported binding site, independent of the kinetic inhibition mode.
    pub binding_site: Option<BindingSite>,
    /// Additional source-reported measurement conditions.
    pub measurement_notes: Option<&'a str>,
}

impl<T: RealField> Default for AssayConditions<'_, T> {
    fn default() -> Self {
        Self {
            temperature: None,
            ph: None,
            substrates: &[],
            inhibitors: &[],
            incubation_duration: None,
            membrane_potential: None,
            expression_host: None,
            conformation: None,
            inhibition_mode: None,
            binding_site: None,
            measurement_notes: None,
        }
    }
}

impl<T: RealField> AssayConditions<'_, T> {
    /// An absent reagent list leaves the observation compound as the substrate.
    pub(crate) fn matches_single_substrate(&self, compound: CompoundId<'_>) -> bool {
        match self.substrates {
            [] => true,
            [substrate] => substrate.compound == compound,
            _ => false,
        }
    }

    /// Validate every reported numeric quantity and source text field.
    ///
    /// # Errors
    /// Returns the first invalid field in temperature, substrate, inhibitor,
    /// duration, potential, conformation and notes order.
    pub fn validate(&self) -> Result<(), AssayError> {
        if self
            .temperature
            .is_some_and(|value| !finite_nonnegative(value.into_base()))
        {
            return Err(AssayError::Temperature);
        }
        if let Some(index) = first_invalid_concentration(self.substrates) {
            return Err(AssayError::SubstrateConcentration(index));
        }
        if let Some(index) = first_invalid_concentration(self.inhibitors) {
            return Err(AssayError::InhibitorConcentration(index));
        }
        if self
            .incubation_duration
            .is_some_and(|value| !finite_nonnegative(value.into_base()))
        {
            return Err(AssayError::IncubationDuration);
        }
        if self
            .membrane_potential
            .is_some_and(|value| !value.into_base().is_finite())
        {
            return Err(AssayError::MembranePotential);
        }
        if let Some(ProteinConformation::Reported(conformation)) = self.conformation
            && !has_text(conformation)
        {
            return Err(AssayError::BlankConformation);
        }
        if self.measurement_notes.is_some_and(|notes| !has_text(notes)) {
            return Err(AssayError::BlankMeasurementNotes);
        }
        Ok(())
    }
}

fn first_invalid_concentration<T: RealField>(reagents: &[AssayReagent<'_, T>]) -> Option<usize> {
    reagents.iter().position(|reagent| {
        reagent
            .concentration
            .is_some_and(|value| !finite_nonnegative(value.into_base()))
    })
}
