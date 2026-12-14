use aequitas::systems::si::quantities::Dimensionless;
use asclepius::ResponseError;
use eunomia::RealField;
use panacea_core::pd::{BlissError, CellKillPanel};

/// Evidence failure or an error from the fused response provider.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PanelError<'s, T> {
    /// The observed monotherapy panel failed validation.
    Evidence(BlissError<'s, T>),
    /// The fused Asclepius provider rejected a partial composition.
    Provider(ResponseError<T>),
}

/// Expected independent kill for the observed monotherapies using the
/// same fused Asclepius fold as modeled courses. Preserves subnormal
/// inputs, as `CellKillPanel::expected_kill` now does on Asclepius 0.6.
///
/// # Errors
/// Returns the first evidence error before composition or a provider error.
#[inline]
pub fn expected_kill<'s, T: RealField, const N: usize>(
    panel: &CellKillPanel<'_, 's, T, N>,
) -> Result<Dimensionless<T>, PanelError<'s, T>> {
    panel.validate().map_err(PanelError::Evidence)?;
    let first = panel.monotherapies[0].fraction_killed.into_base();
    panel.monotherapies[1..]
        .iter()
        .try_fold(first, |total, record| {
            super::union(total, record.fraction_killed.into_base())
        })
        .map(Dimensionless::from_base)
        .map_err(PanelError::Provider)
}
