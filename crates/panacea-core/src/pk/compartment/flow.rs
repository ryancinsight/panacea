use aequitas::systems::si::quantities::VolumetricFlowRate;
use eunomia::RealField;

use super::CompartmentIndex;
use crate::pk::numeric::{Normalized, normal_floor};

/// A directed clearance coefficient for one mapped species.
///
/// The amount flux is `clearance * source_concentration`. It is subtracted
/// from the source and credited to the destination when one is configured.
/// The coefficient represents solute clearance at fixed compartment volumes.
#[derive(Clone, Copy, Debug)]
pub struct SoluteTransfer<T> {
    /// Index of the source compartment.
    pub source: CompartmentIndex,
    /// Index of the receiving compartment, or `None` for external loss.
    pub destination: Option<CompartmentIndex>,
    /// Position of the solute in the common species order.
    pub species: usize,
    /// Finite nonnegative volume per time.
    pub clearance: VolumetricFlowRate<T>,
}

#[inline]
pub(super) fn concentration_rates<T: RealField>(
    clearance: T,
    concentration: T,
    source_volume: T,
    destination_volume: Option<T>,
) -> Option<(T, Option<T>)> {
    let flux = clearance * concentration;
    if flux >= normal_floor::<T>() && flux.is_finite() {
        return Some((
            flux / source_volume,
            destination_volume.map(|volume| flux / volume),
        ));
    }
    scaled_rates(clearance, concentration, source_volume, destination_volume)
}

#[cold]
#[inline(never)]
fn scaled_rates<T: RealField>(
    clearance: T,
    concentration: T,
    source_volume: T,
    destination_volume: Option<T>,
) -> Option<(T, Option<T>)> {
    // All operands are positive and finite. Keep the flux on a normalized
    // lattice until division recovers the derivative's range.
    let clearance = Normalized::positive(clearance)?;
    let concentration = Normalized::positive(concentration)?;
    let significand = clearance.significand * concentration.significand;
    let exponent = clearance.exponent.checked_add(concentration.exponent)?;
    let rate = |volume| {
        let volume = Normalized::positive(volume)?;
        let exponent = exponent.checked_sub(volume.exponent)?;
        Some((significand / volume.significand).scale_binary(exponent))
    };

    let source = rate(source_volume)?;
    let destination = match destination_volume {
        Some(volume) => Some(rate(volume)?),
        None => None,
    };
    Some((source, destination))
}
