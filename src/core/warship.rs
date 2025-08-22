//! Core warship entity

use std::collections::HashMap;
use crate::utils::{Speed, Distance, Position};

/// Simplified sensor contact
#[derive(Debug, Clone)]
pub struct SensorContact {
    pub id: String,
    pub bearing: f64,
    pub range: Distance,
    pub contact_type: String,
}

impl SensorContact {
    pub fn new(id: String, bearing: f64, range: Distance, contact_type: String) -> Self {
        Self { id, bearing, range, contact_type }
    }
}

/// Simplified sensor system
#[derive(Debug, Clone)]
pub struct SensorSystem {
    pub active: bool,
    pub contacts: Vec<SensorContact>,
}

impl SensorSystem {
    pub fn new() -> Self {
        Self {
            active: true,
            contacts: Vec::new(),
        }
    }
    
    pub fn scan(&mut self) -> Vec<SensorContact> {
        // Simulate detecting some contacts
        self.contacts.clear();
        
        if self.active {
            // Add some simulated contacts
            self.contacts.push(SensorContact::new(
                "Contact-001".to_string(),
                45.0,
                Distance::from_nautical_miles(12.5),
                "Unknown".to_string(),
            ));
            
            self.contacts.push(SensorContact::new(
                "Contact-002".to_string(),
                120.0,
                Distance::from_nautical_miles(8.2),
                "Merchant".to_string(),
            ));
        }
        
        self.contacts.clone()
    }
    
    pub fn contact_count(&self) -> usize {
        self.contacts.len()
    }
    
    pub fn has_hostile_contacts(&self) -> bool {
        self.contacts.iter().any(|c| c.contact_type == "Hostile")
    }
}

/// Simplified health system
#[derive(Debug, Clone)]
pub struct Health {
    pub overall: f64,
    pub systems: HashMap<String, f64>,
}

impl Health {
    pub fn new() -> Self {
        let mut systems = HashMap::new();
        systems.insert("Propulsion".to_string(), 100.0);
        systems.insert("Sensors".to_string(), 100.0);
        systems.insert("Weapons".to_string(), 100.0);
        systems.insert("Navigation".to_string(), 100.0);
        
        Self {
            overall: 100.0,
            systems,
        }
    }
    
    pub fn overall_health(&self) -> f64 {
        self.overall
    }
}

impl std::fmt::Display for Health {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Overall: {:.1}%", self.overall)
    }
}

/// Simplified condition system
#[derive(Debug, Clone)]
pub struct Condition {
    pub readiness: String,
    pub alert_status: String,
}

impl Condition {
    pub fn new() -> Self {
        Self {
            readiness: "Normal".to_string(),
            alert_status: "Green".to_string(),
        }
    }
    
    pub fn set_high_readiness(&mut self) {
        self.readiness = "High".to_string();
        self.alert_status = "Yellow".to_string();
    }
    
    pub fn is_high_readiness(&self) -> bool {
        self.readiness == "High"
    }
}

impl std::fmt::Display for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Readiness: {}, Alert: {}", self.readiness, self.alert_status)
    }
}

/// Simplified warship
#[derive(Debug, Clone)]
pub struct Warship {
    pub name: String,
    pub hull_number: String,
    pub position: Position,
    pub sensors: SensorSystem,
    pub health: Health,
    pub condition: Condition,
}

impl Warship {
    pub fn new(name: String, hull_number: String) -> Self {
        Self {
            name,
            hull_number,
            position: Position::new(0.0, 0.0),
            sensors: SensorSystem::new(),
            health: Health::new(),
            condition: Condition::new(),
        }
    }
    
    pub fn name(&self) -> &str {
        &self.name
    }
    
    pub fn hull_number(&self) -> &str {
        &self.hull_number
    }
    
    pub fn position(&self) -> &Position {
        &self.position
    }
    
    pub fn set_position(&mut self, position: Position) {
        self.position = position;
    }
    
    pub fn set_speed(&mut self, speed: Speed) {
        self.position.speed = speed;
    }
    
    pub fn sensors(&mut self) -> &mut SensorSystem {
        &mut self.sensors
    }
    
    pub fn health(&self) -> &Health {
        &self.health
    }
    
    pub fn condition(&self) -> &Condition {
        &self.condition
    }
    
    pub fn set_condition(&mut self, condition: Condition) {
        self.condition = condition;
    }
}

impl std::fmt::Display for Warship {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} ({})", self.name, self.hull_number)
    }
}
