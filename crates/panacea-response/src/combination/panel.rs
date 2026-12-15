use aequitas::systems::si::quantities::Dimensionless;
use asclepius::ResponseError;
use eunomia::RealField;
use panacea_core::pd::{BlissError, CellKillPanel};

/// Evidence failure or an error from the fused response provider.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PanelError<'s, T> {
    /// The panel failed validation or its positive response was unresolved.
    Evidence(BlissError<'s, T>),
    /// The fused Asclepius provider rejected a partial composition.
    Provider(ResponseError<T>),
}

/// Evaluate the observed panel through [`CellKillPanel::expected_kill`].
/// Modeled courses and interval corners use the same ordered Asclepius pairs.
///
/// # Errors
/// Returns the first evidence error, an unresolved response or a provider error.
#[inline]
pub fn expected_kill<'s, T: RealField, const N: usize>(
    panel: &CellKillPanel<'_, 's, T, N>,
) -> Result<Dimensionless<T>, PanelError<'s, T>> {
    panel.expected_kill().map_err(|error| match error {
        BlissError::Provider(source) => PanelError::Provider(source),
        other => PanelError::Evidence(other),
    })
}
