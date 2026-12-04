use aequitas::systems::si::quantities::Volume;
use eunomia::RealField;
use horae::system::ExplicitSystem;

use crate::validation::{finite_nonnegative, finite_positive};

use super::{ConfigurationError, SoluteTransfer, TransportOnly};

/// Constant-volume compartment with an optional borrowed reaction network.
#[derive(Debug)]
pub struct Compartment<'a, T: RealField, R = TransportOnly> {
    /// Strictly positive, finite well-mixed volume.
    pub volume: Volume<T>,
    /// Homogeneous kinetics over the common positional species order.
    pub reactions: Option<&'a R>,
}

/// A validated, allocation-free concentration balance over borrowed topology.
#[derive(Debug)]
pub struct CompartmentSystem<'a, T: RealField, R = TransportOnly> {
    pub(super) compartments: &'a [Compartment<'a, T, R>],
    pub(super) transfers: &'a [SoluteTransfer<T>],
    pub(super) species: usize,
}

impl<'a, T: RealField, R: ExplicitSystem<T>> CompartmentSystem<'a, T, R> {
    /// Validate volumes and transfer endpoints once.
    ///
    /// `species` specifies the common block length. The caller associates
    /// network species and transfers with the same positional order. Each
    /// reaction system checks its own state dimension on evaluation.
    ///
    /// # Errors
    /// Returns a contextual error for invalid dimensions, volumes or transfers.
    pub fn new(
        species: usize,
        compartments: &'a [Compartment<'a, T, R>],
        transfers: &'a [SoluteTransfer<T>],
    ) -> Result<Self, ConfigurationError> {
        if species == 0 || compartments.is_empty() {
            return Err(ConfigurationError::Empty);
        }
        compartments
            .len()
            .checked_mul(species)
            .ok_or(ConfigurationError::StateSizeOverflow)?;

        for (index, compartment) in compartments.iter().enumerate() {
            if !finite_positive(compartment.volume.into_base()) {
                return Err(ConfigurationError::Volume { compartment: index });
            }
        }

        for (index, transfer) in transfers.iter().enumerate() {
            if transfer.source.get() >= compartments.len() {
                return Err(ConfigurationError::TransferSource { transfer: index });
            }
            if transfer.destination.is_some_and(|destination| {
                destination.get() >= compartments.len() || destination == transfer.source
            }) {
                return Err(ConfigurationError::TransferDestination { transfer: index });
            }
            if transfer.species >= species {
                return Err(ConfigurationError::TransferSpecies { transfer: index });
            }
            if !finite_nonnegative(transfer.clearance.into_base()) {
                return Err(ConfigurationError::Clearance { transfer: index });
            }
        }

        Ok(Self {
            compartments,
            transfers,
            species,
        })
    }

    /// Length of each concentration, derivative, and integration workspace state.
    #[must_use]
    pub const fn state_len(&self) -> usize {
        // Construction verifies the product. Both dimensions remain immutable.
        self.compartments.len() * self.species
    }
}
