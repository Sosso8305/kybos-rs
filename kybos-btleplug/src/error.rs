/// Errors returned by this crate.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// Error from the Bluetooth stack.
    #[error("Bluetooth error: {0}")]
    Bluetooth(#[from] btleplug::Error),
    /// The system has no Bluetooth adapter.
    #[error("no Bluetooth adapter found")]
    NoAdapter,
    /// The device does not expose the characteristics of a die.
    #[error("the device is not a GoDice die")]
    NotADie,
    /// The die did not answer a request in time.
    #[error("the die did not answer in time")]
    Timeout,
    /// The die is disconnected.
    #[error("the die is disconnected")]
    Disconnected,
}

/// Result type of this crate.
pub type Result<T, E = Error> = std::result::Result<T, E>;
