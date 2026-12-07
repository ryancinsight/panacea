use core::convert::Infallible;

use eunomia::RealField;
use horae::{system::ExplicitSystem, time::Instant};

/// Uninhabited reaction type for a system that has only solute transport.
///
/// Construct each compartment with `reactions: None`. No local reaction
/// evaluation can be dispatched for this specialization.
#[derive(Debug)]
pub enum TransportOnly {}

impl<T: RealField> ExplicitSystem<T> for TransportOnly {
    type Error = Infallible;

    fn evaluate(
        &self,
        _time: Instant<T>,
        _state: &[T],
        _derivative: &mut [T],
    ) -> Result<(), Self::Error> {
        match *self {}
    }
}
