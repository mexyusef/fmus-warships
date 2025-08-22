//! Position and coordinate utilities

use crate::utils::units::Speed;

/// Represents a position with latitude, longitude, speed, and heading
#[derive(Debug, Clone, PartialEq)]
pub struct Position {
    pub latitude: f64,
    pub longitude: f64,
    pub speed: Speed,
    pub heading: f64,
}

impl Position {
    /// Create a new position with zero speed and heading
    pub fn new(latitude: f64, longitude: f64) -> Self {
        Self {
            latitude,
            longitude,
            speed: Speed::from_knots(0.0),
            heading: 0.0,
        }
    }
    
    /// Create a new position with specified speed and heading
    pub fn with_speed_and_heading(latitude: f64, longitude: f64, speed: Speed, heading: f64) -> Self {
        Self {
            latitude,
            longitude,
            speed,
            heading,
        }
    }
}

impl std::fmt::Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.4}°N, {:.4}°E @ {:.1} kts, heading {:.0}°", 
               self.latitude, self.longitude, self.speed.knots(), self.heading)
    }
}
