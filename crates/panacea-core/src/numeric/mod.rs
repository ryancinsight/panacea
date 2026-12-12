//! Shared range-preserving arithmetic on the native scalar lattice.

mod normalized;
mod saturation;

pub(crate) use normalized::Normalized;
pub(crate) use saturation::SaturatingFlux;
