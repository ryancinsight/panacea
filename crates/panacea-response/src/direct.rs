use aequitas::systems::si::quantities::{Dimensionless, MolarConcentration};
use asclepius::{
    BiologicalResponse, Probability,
    response::pharmacology::{Hill, HillError},
};
use eunomia::RealField;
use panacea_core::{
    EvidenceKind,
    pd::{CellKillFit, CellKillObservation, FitError},
};
use provider_units::systems::si::quantities as provider;

/// Failure preparing a direct response model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirectError<'source> {
    /// The assay evidence failed qualification.
    Fit(FitError<'source>),
    /// The provider rejected the shape parameters.
    Law(HillError),
}

/// A validated, reusable Hill curve borrowing the complete assay fit.
#[derive(Clone, Copy, Debug)]
pub struct DirectCellKill<'fit, 'source, T: RealField> {
    fit: &'fit CellKillFit<'fit, 'source, T>,
    law: Hill<T>,
}

// Aequitas 0.5 and 0.6 share the mol/m³ base and the Eunomia scalar.
#[inline]
fn concentration<T: RealField>(value: MolarConcentration<T>) -> provider::MolarConcentration<T> {
    provider::MolarConcentration::from_base(value.into_base())
}

impl<'fit, 'source, T: RealField> DirectCellKill<'fit, 'source, T> {
    /// Qualify an EC50 fit once for repeated predictions.
    ///
    /// # Errors
    /// Returns the evidence or provider rejection for an invalid fit.
    #[inline]
    pub fn new(fit: &'fit CellKillFit<'fit, 'source, T>) -> Result<Self, DirectError<'source>> {
        let midpoint = fit.point_ec50().map_err(DirectError::Fit)?;
        let ceiling = Probability::new(fit.maximum.value.into_base())
            .map_err(|_| DirectError::Fit(FitError::Maximum))?;
        let law = Hill::new(
            concentration(midpoint),
            provider::Dimensionless::from_base(fit.hill.value.into_base()),
            ceiling,
        )
        .map_err(DirectError::Law)?;
        Ok(Self { fit, law })
    }

    /// Original parameter evidence, including the specimen and control basis.
    #[must_use]
    pub const fn fit(&self) -> &'fit CellKillFit<'fit, 'source, T> {
        self.fit
    }

    /// Predict treatment-attributable kill on the fit's assay basis.
    /// Parameter uncertainties remain on the fit. The point prediction
    /// carries no estimate of predictive uncertainty.
    ///
    /// # Errors
    /// Rejects invalid concentrations and unresolved positive effects.
    #[inline]
    pub fn predict(
        &self,
        exposure: MolarConcentration<T>,
    ) -> Result<CellKillObservation<'source, T>, HillError> {
        let fraction = self.law.evaluate(concentration(exposure))?;
        Ok(CellKillObservation {
            agent: self.fit.agent,
            concentration: Some(exposure),
            fraction_killed: Dimensionless::from_base(fraction.get()),
            uncertainty: None,
            evidence: EvidenceKind::Predicted,
        })
    }
}
