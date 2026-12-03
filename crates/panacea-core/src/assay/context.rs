use eunomia::RealField;

use super::AssayConditions;

/// Assay methodology reported by the source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssayMethod<'a> {
    /// Binding measured using a radiolabeled ligand.
    RadioligandBinding,
    /// Binding measured using a fluorescence readout.
    FluorescenceBinding,
    /// Substrate uptake measurement.
    SubstrateUptake,
    /// Enzyme activity measurement.
    EnzymeActivity,
    /// Functional response measurement.
    FunctionalResponse,
    /// Source-reported methodology outside the named categories.
    Reported(&'a str),
}

/// Assay method, protocol provenance and experimental conditions for one observation.
#[derive(Clone, Copy, Debug)]
pub struct AssayContext<'a, T: RealField> {
    /// Methodology if reported.
    pub method: Option<AssayMethod<'a>>,
    /// Borrowed protocol identifier or source description if reported.
    pub protocol: Option<&'a str>,
    /// Conditions at which the observation was made.
    pub conditions: AssayConditions<'a, T>,
}

/// The first invalid assay field in validation order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssayError {
    /// Both method and protocol are absent.
    MissingMethodOrProtocol,
    /// A source-reported methodology is blank.
    BlankMethod,
    /// A supplied protocol identifier or description is blank.
    BlankProtocol,
    /// Absolute temperature is negative or nonfinite.
    Temperature,
    /// Substrate concentration at this zero-based index is negative or nonfinite.
    SubstrateConcentration(usize),
    /// Inhibitor concentration at this zero-based index is negative or nonfinite.
    InhibitorConcentration(usize),
    /// Incubation duration is negative or nonfinite.
    IncubationDuration,
    /// Membrane potential is nonfinite.
    MembranePotential,
    /// A source-reported conformation is blank.
    BlankConformation,
    /// Supplied measurement notes are blank.
    BlankMeasurementNotes,
}

impl<T: RealField> AssayContext<'_, T> {
    /// Validate the recorded assay method, protocol and conditions.
    ///
    /// # Errors
    /// Returns the first invalid field, checking method and protocol before conditions.
    pub fn validate(&self) -> Result<(), AssayError> {
        if self.method.is_none() && self.protocol.is_none() {
            return Err(AssayError::MissingMethodOrProtocol);
        }
        if let Some(AssayMethod::Reported(method)) = self.method
            && method.trim().is_empty()
        {
            return Err(AssayError::BlankMethod);
        }
        if self
            .protocol
            .is_some_and(|protocol| protocol.trim().is_empty())
        {
            return Err(AssayError::BlankProtocol);
        }
        self.conditions.validate()
    }
}
