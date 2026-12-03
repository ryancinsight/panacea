use eunomia::RealField;

/// A finite, dimensionless reported pH, defined by −log₁₀ of hydrogen-ion activity.
#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(transparent)]
pub struct Ph<T: RealField>(T);

impl<T: RealField> Ph<T> {
    /// Store a finite pH in its original precision.
    ///
    /// For a finite positive activity the logarithm can have either sign.
    /// The usual aqueous reference interval places no bound on this data type.
    #[must_use]
    pub fn new(value: T) -> Option<Self> {
        value.is_finite().then_some(Self(value))
    }

    /// Return the value supplied by the source.
    #[must_use]
    pub const fn get(self) -> T {
        self.0
    }
}
