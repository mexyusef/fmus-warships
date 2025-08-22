//! Error handling for the FMUS Warships library

use std::fmt;

/// Main error type for the FMUS Warships library
#[derive(Debug)]
pub enum WarshipError {
    /// Invalid input parameter
    InvalidInput(String),
    /// System operation failed
    SystemFailure(String),
    /// Configuration error
    Configuration(String),
    /// IO error
    Io(std::io::Error),
    /// Serialization error
    Serialization(String),
}

impl fmt::Display for WarshipError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WarshipError::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
            WarshipError::SystemFailure(msg) => write!(f, "System failure: {}", msg),
            WarshipError::Configuration(msg) => write!(f, "Configuration error: {}", msg),
            WarshipError::Io(err) => write!(f, "IO error: {}", err),
            WarshipError::Serialization(msg) => write!(f, "Serialization error: {}", msg),
        }
    }
}

impl std::error::Error for WarshipError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            WarshipError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<std::io::Error> for WarshipError {
    fn from(err: std::io::Error) -> Self {
        WarshipError::Io(err)
    }
}

/// Result type alias for the library
pub type Result<T> = std::result::Result<T, WarshipError>;
