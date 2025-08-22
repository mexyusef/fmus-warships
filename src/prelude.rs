//! Commonly used imports for the fmus-warships library
//!
//! This module re-exports the most frequently used types, traits, and functions
//! to make them easier to import.

// Core types
pub use crate::core::warship::{Warship, WarshipBuilder};
pub use crate::core::capability::Capability;
pub use crate::core::nation::Nation;
pub use crate::core::registry::Registry;
pub use crate::core::fleet::Fleet;

// Warship types
pub use crate::types::destroyer::Destroyer;
pub use crate::types::frigate::Frigate;
pub use crate::types::carrier::Carrier;
pub use crate::types::submarine::Submarine;
pub use crate::types::cruiser::Cruiser;
pub use crate::types::corvette::Corvette;
pub use crate::types::amphibious::Amphibious;

// Ship classes
pub use crate::classes::arleigh_burke::ArleighBurke;
pub use crate::classes::nimitz::Nimitz;

// Systems
pub use crate::systems::propulsion::PropulsionSystem;
pub use crate::systems::weapons::WeaponSystem;
pub use crate::systems::sensors::SensorSystem;

// State management
pub use crate::state::position::Position;
pub use crate::state::health::Health;
pub use crate::state::condition::Condition;
pub use crate::state::telemetry::Telemetry;

// Simulation
pub use crate::simulation::scenario::Scenario;
pub use crate::simulation::engine::Simulation;

// Utilities
pub use crate::utils::units::{Speed, Distance, Weight, Displacement};
pub use crate::utils::geometry::{Coordinates, Location};

// Error handling
pub use crate::error::WarshipError; 