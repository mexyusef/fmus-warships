//! Minimal working example of the FMUS Warships library
//!
//! This example demonstrates the basic functionality with a simplified
//! implementation that compiles and runs successfully.

use std::collections::HashMap;

// Simplified units
#[derive(Debug, Clone, PartialEq)]
pub struct Speed {
    pub knots: f64,
}

impl Speed {
    pub fn from_knots(knots: f64) -> Self {
        Self { knots }
    }
    
    pub fn knots(&self) -> f64 {
        self.knots
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Distance {
    pub nautical_miles: f64,
}

impl Distance {
    pub fn from_nautical_miles(nm: f64) -> Self {
        Self { nautical_miles: nm }
    }
    
    pub fn nautical_miles(&self) -> f64 {
        self.nautical_miles
    }
}

// Simplified position
#[derive(Debug, Clone)]
pub struct Position {
    pub latitude: f64,
    pub longitude: f64,
    pub speed: Speed,
    pub heading: f64,
}

impl Position {
    pub fn new(lat: f64, lon: f64) -> Self {
        Self {
            latitude: lat,
            longitude: lon,
            speed: Speed::from_knots(0.0),
            heading: 0.0,
        }
    }
}

impl std::fmt::Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.4}°N, {:.4}°E @ {:.1} kts, heading {:.0}°", 
               self.latitude, self.longitude, self.speed.knots(), self.heading)
    }
}

// Simplified sensor contact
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

// Simplified sensor system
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

// Simplified health system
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

// Simplified condition system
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

// Simplified warship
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("FMUS Warships - Minimal Example");
    println!("===============================");

    // Create a destroyer
    let mut destroyer = Warship::new(
        "USS John S. McCain".to_string(),
        "DDG-56".to_string(),
    );

    // Set initial position (near Japan)
    let initial_position = Position::new(35.0, 140.0);
    destroyer.set_position(initial_position);
    destroyer.set_speed(Speed::from_knots(15.0));

    println!("\n1. Initial Status:");
    print_warship_status(&destroyer);

    // Set high readiness
    println!("\n2. Setting high readiness...");
    let mut condition = destroyer.condition().clone();
    condition.set_high_readiness();
    destroyer.set_condition(condition);
    print_warship_status(&destroyer);

    // Move the ship
    println!("\n3. Moving to new position...");
    let new_position = Position::new(36.0, 141.0);
    destroyer.set_position(new_position);
    destroyer.set_speed(Speed::from_knots(20.0));
    print_warship_status(&destroyer);

    // Perform sensor scan
    println!("\n4. Performing sensor scan...");
    let contacts = destroyer.sensors().scan();
    println!("   Detected {} contacts:", contacts.len());
    for (i, contact) in contacts.iter().enumerate() {
        println!("   Contact {}: {} at {:.1} nm, bearing {:.0}° ({})", 
                 i + 1, 
                 contact.id,
                 contact.range.nautical_miles(),
                 contact.bearing,
                 contact.contact_type);
    }

    println!("\nMinimal example completed successfully!");
    Ok(())
}

fn print_warship_status(destroyer: &Warship) {
    println!("   Ship: {}", destroyer);
    println!("   Position: {}", destroyer.position());
    println!("   Condition: {}", destroyer.condition());
    println!("   Health: {}", destroyer.health());
    println!("   Sensor Contacts: {}", destroyer.sensors.contact_count());
    
    if destroyer.sensors.has_hostile_contacts() {
        println!("   ⚠️  HOSTILE CONTACTS DETECTED!");
    }
}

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
    fn test_position_update() {
        let mut destroyer = Warship::new(
            "USS Test".to_string(),
            "DDG-999".to_string(),
        );
        
        let new_position = Position::new(35.0, 140.0);
        destroyer.set_position(new_position);
        
        assert_eq!(destroyer.position().latitude, 35.0);
        assert_eq!(destroyer.position().longitude, 140.0);
    }

    #[test]
    fn test_sensor_scan() {
        let mut destroyer = Warship::new(
            "USS Test".to_string(),
            "DDG-999".to_string(),
        );
        
        let contacts = destroyer.sensors().scan();
        assert!(contacts.len() > 0);
    }

    #[test]
    fn test_condition_change() {
        let mut destroyer = Warship::new(
            "USS Test".to_string(),
            "DDG-999".to_string(),
        );
        
        let mut condition = destroyer.condition().clone();
        condition.set_high_readiness();
        destroyer.set_condition(condition);
        
        assert!(destroyer.condition().is_high_readiness());
    }
}
