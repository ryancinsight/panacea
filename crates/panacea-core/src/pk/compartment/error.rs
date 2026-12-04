use core::convert::Infallible;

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
