use aequitas::systems::si::quantities::{Dimensionless, MolarConcentration};
use asclepius::{
    BiologicalResponse, Probability,
    response::pharmacology::{Hill, HillError},
};
use eunomia::RealField;
use panacea_core::{
    EvidenceKind,
    pd::{CellKillAgent, CellKillFit, CellKillObservation, FitError},
};
mod units;
use units::{concentration, slope};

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

/// Validated numerical parameters, separated from borrowed assay records
/// for use by owned futures. Asclepius still evaluates every prediction.
#[derive(Clone, Copy)]
pub(crate) struct Curve<T: RealField> {
    law: Hill<T>,
    pub(crate) midpoint: MolarConcentration<T>,
    pub(crate) ceiling: T,
}

impl<T: RealField> Curve<T> {
    #[inline]
    pub(crate) fn fraction(&self, exposure: MolarConcentration<T>) -> Result<T, HillError> {
        self.law
            .evaluate(concentration(exposure))
            .map(Probability::get)
    }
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
        let law = Hill::new(concentration(midpoint), slope(fit.hill.value), ceiling)
            .map_err(DirectError::Law)?;
        Ok(Self { fit, law })
    }

    /// Original parameter evidence, including the specimen and control basis.
    #[must_use]
    pub const fn fit(&self) -> &'fit CellKillFit<'fit, 'source, T> {
        self.fit
    }

    #[inline]
    pub(crate) fn matches_agent(&self, agent: CellKillAgent<'_>, source: &str) -> bool {
        self.fit.agent.matches(self.fit.assay.source, agent, source)
    }

    #[inline]
    pub(crate) fn curve(&self) -> Curve<T> {
        Curve {
            law: self.law,
            midpoint: self.fit.ec50.reference_value(),
            ceiling: self.fit.maximum.value.into_base(),
        }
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
        let fraction = self.curve().fraction(exposure)?;
        Ok(CellKillObservation {
            agent: self.fit.agent,
            concentration: Some(exposure),
            fraction_killed: Dimensionless::from_base(fraction),
            uncertainty: None,
            evidence: EvidenceKind::Predicted,
        })
    }
}

pub(crate) enum PanelMismatch {
    Assay(usize),
    Agent(usize),
}

/// Both interval and time-course panels require the same assay object
/// and the same ordered agent identities, including label namespaces.
#[inline]
pub(crate) fn match_panel<'s, T: RealField, R, const N: usize>(
    models: &[DirectCellKill<'_, '_, T>; N],
    records: &[R; N],
    identity: impl Fn(&R) -> (CellKillAgent<'s>, &'s str),
) -> Result<(), PanelMismatch> {
    for (agent, (model, record)) in models.iter().zip(records).enumerate() {
        if !core::ptr::eq(model.fit().assay, models[0].fit().assay) {
            return Err(PanelMismatch::Assay(agent));
        }
        let (id, source) = identity(record);
        if !model.matches_agent(id, source) {
            return Err(PanelMismatch::Agent(agent));
        }
    }
    Ok(())
}
