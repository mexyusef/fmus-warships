//! Utility modules for the FMUS Warships library

pub mod units;
pub mod position;

// Re-export commonly used items
pub use units::{Speed, Distance};
pub use position::Position;
