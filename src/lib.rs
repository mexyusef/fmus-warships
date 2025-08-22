//! # FMUS Warships
//!
//! A comprehensive Rust library for modeling and simulating naval warships and their systems.
//!
//! ## Quick Start
//!
//! ```rust
//! use fmus_warships::{Warship, Speed, Position};
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     // Create a destroyer
//!     let mut destroyer = Warship::new(
//!         "USS John S. McCain".to_string(),
//!         "DDG-56".to_string(),
//!     );
//!
//!     // Set position and speed
//!     let position = Position::new(35.0, 140.0);
//!     destroyer.set_position(position);
//!     destroyer.set_speed(Speed::from_knots(20.0));
//!
//!     Ok(())
//! }
//! ```

// Core modules
pub mod core;
pub mod utils;
pub mod error;

// Re-export commonly used types for convenience
pub use core::warship::Warship;
pub use utils::units::{Speed, Distance};
pub use utils::position::Position;
pub use error::{Result, WarshipError};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_warship() {
        let destroyer = Warship::new(
            "USS Test".to_string(),
            "DDG-999".to_string(),
        );
        assert_eq!(destroyer.name(), "USS Test");
        assert_eq!(destroyer.hull_number(), "DDG-999");
    }

    #[test]
    fn test_speed_units() {
        let speed = Speed::from_knots(20.0);
        assert_eq!(speed.knots(), 20.0);
        assert!((speed.meters_per_second() - 10.288).abs() < 0.01);
    }

    #[test]
    fn test_distance_units() {
        let distance = Distance::from_nautical_miles(10.0);
        assert_eq!(distance.nautical_miles(), 10.0);
        assert!((distance.meters() - 18520.0).abs() < 1.0);
    }

    #[test]
    fn test_position() {
        let position = Position::new(35.0, 140.0);
        assert_eq!(position.latitude, 35.0);
        assert_eq!(position.longitude, 140.0);
        assert_eq!(position.speed.knots(), 0.0);
        assert_eq!(position.heading, 0.0);
    }

    #[test]
    fn test_warship_operations() {
        let mut destroyer = Warship::new(
            "USS Test".to_string(),
            "DDG-999".to_string(),
        );

        // Test position update
        let new_position = Position::new(35.0, 140.0);
        destroyer.set_position(new_position);
        assert_eq!(destroyer.position().latitude, 35.0);
        assert_eq!(destroyer.position().longitude, 140.0);

        // Test speed update
        destroyer.set_speed(Speed::from_knots(25.0));
        assert_eq!(destroyer.position().speed.knots(), 25.0);

        // Test sensor scan
        let contacts = destroyer.sensors().scan();
        assert!(contacts.len() > 0);

        // Test condition change
        let mut condition = destroyer.condition().clone();
        condition.set_high_readiness();
        destroyer.set_condition(condition);
        assert!(destroyer.condition().is_high_readiness());
    }
}
