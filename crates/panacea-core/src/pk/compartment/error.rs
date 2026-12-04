use core::{convert::Infallible, fmt};

/// An invalid compartment configuration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ConfigurationError {
    /// At least one species and one compartment are required.
    Empty,
    /// The compartment-major state length overflows `usize`.
    StateSizeOverflow,
    /// A compartment volume is nonfinite or nonpositive.
    Volume {
        /// Index of the compartment.
        compartment: usize,
    },
    /// A transfer references an undeclared source compartment.
    TransferSource {
        /// Index of the transfer.
        transfer: usize,
    },
    /// A transfer references its source or an undeclared destination.
    TransferDestination {
        /// Index of the transfer.
        transfer: usize,
    },
    /// A transfer references an undeclared species.
    TransferSpecies {
        /// Index of the transfer.
        transfer: usize,
    },
    /// A transfer clearance is nonfinite or negative.
    Clearance {
        /// Index of the transfer.
        transfer: usize,
    },
}

impl fmt::Display for ConfigurationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Empty => formatter.write_str("at least one species and compartment are required"),
            Self::StateSizeOverflow => {
                formatter.write_str("compartment state length overflows usize")
            }
            Self::Volume { compartment } => write!(
                formatter,
                "compartment {compartment} needs a finite positive volume"
            ),
            Self::TransferSource { transfer } => {
                write!(
                    formatter,
                    "transfer {transfer} has an undeclared source compartment"
                )
            }
            Self::TransferDestination { transfer } => {
                write!(
                    formatter,
                    "transfer {transfer} needs a distinct declared destination"
                )
            }
            Self::TransferSpecies { transfer } => {
                write!(formatter, "transfer {transfer} has an undeclared species")
            }
            Self::Clearance { transfer } => {
                write!(
                    formatter,
                    "transfer {transfer} needs a finite nonnegative clearance"
                )
            }
        }
    }
}

impl core::error::Error for ConfigurationError {}

/// A concentration balance could not be evaluated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BalanceError<E = Infallible> {
    /// State and derivative lengths must equal the configured state length.
    Shape {
        /// Configured total state length.
        expected: usize,
        /// Supplied concentration slice length.
        state: usize,
        /// Supplied derivative slice length.
        derivative: usize,
    },
    /// A concentration is nonfinite or negative.
    Concentration {
        /// Index in the compartment-major state.
        index: usize,
    },
    /// The local reaction provider rejected a compartment evaluation.
    Reaction {
        /// Index of the compartment.
        compartment: usize,
        /// Error reported by the configured reaction system.
        error: E,
    },
    /// The scalar could not normalize a positive transport operand.
    Scaling {
        /// Index of the transfer.
        transfer: usize,
    },
    /// An accumulated concentration derivative is nonfinite.
    Derivative {
        /// Index in the compartment-major derivative.
        index: usize,
    },
}

impl<E: fmt::Display> fmt::Display for BalanceError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Shape {
                expected,
                state,
                derivative,
            } => write!(
                formatter,
                "state and derivative lengths must be {expected}, got {state} and {derivative}"
            ),
            Self::Concentration { index } => {
                write!(
                    formatter,
                    "concentration {index} must be finite and nonnegative"
                )
            }
            Self::Reaction { compartment, error } => {
                write!(formatter, "reaction in compartment {compartment}: {error}")
            }
            Self::Scaling { transfer } => {
                write!(
                    formatter,
                    "transfer {transfer} could not normalize its operands"
                )
            }
            Self::Derivative { index } => {
                write!(formatter, "concentration derivative {index} is nonfinite")
            }
        }
    }
}

impl<E: core::error::Error + 'static> core::error::Error for BalanceError<E> {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        // The standard Error boundary erases the concrete provider error.
        match self {
            Self::Reaction { error, .. } => Some(error),
            _ => None,
        }
    }
}
