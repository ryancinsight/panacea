use core::num::NonZeroUsize;

/// Position of a compartment in the borrowed model topology.
///
/// The optional destination of a transfer occupies one machine word.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CompartmentIndex(NonZeroUsize);

impl CompartmentIndex {
    /// Encode a zero-based index. The value `usize::MAX` has no encoding
    /// and cannot be a valid index of a compartment slice.
    #[must_use]
    pub const fn new(index: usize) -> Option<Self> {
        match NonZeroUsize::new(index.wrapping_add(1)) {
            Some(encoded) => Some(Self(encoded)),
            None => None,
        }
    }

    /// Return the zero-based index.
    #[inline]
    #[must_use]
    pub const fn get(self) -> usize {
        self.0.get() - 1
    }
}
