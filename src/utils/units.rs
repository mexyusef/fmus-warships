//! Unit conversion and measurement types
//!
//! This module provides comprehensive unit handling for naval
//! measurements including speed, distance, weight, and displacement.

use std::fmt;
use serde::{Serialize, Deserialize};

/// Represents speed measurements with conversion capabilities
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Speed {
    /// Speed in meters per second (base unit)
    meters_per_second: f64,
}

impl Speed {
    /// Creates a speed from knots
    pub fn from_knots(knots: f64) -> Self {
        Self {
            meters_per_second: knots * 0.514444, // 1 knot = 0.514444 m/s
        }
    }

    /// Creates a speed from meters per second
    pub fn from_meters_per_second(mps: f64) -> Self {
        Self {
            meters_per_second: mps,
        }
    }

    /// Creates a speed from kilometers per hour
    pub fn from_kilometers_per_hour(kph: f64) -> Self {
        Self {
            meters_per_second: kph / 3.6, // 1 km/h = 1/3.6 m/s
        }
    }

    /// Creates a speed from miles per hour
    pub fn from_miles_per_hour(mph: f64) -> Self {
        Self {
            meters_per_second: mph * 0.44704, // 1 mph = 0.44704 m/s
        }
    }
    
    /// Returns speed in knots
    pub fn knots(&self) -> f64 {
        self.meters_per_second / 0.514444
    }

    /// Returns speed in meters per second
    pub fn meters_per_second(&self) -> f64 {
        self.meters_per_second
    }

    /// Returns speed in kilometers per hour
    pub fn kilometers_per_hour(&self) -> f64 {
        self.meters_per_second * 3.6
    }

    /// Returns speed in miles per hour
    pub fn miles_per_hour(&self) -> f64 {
        self.meters_per_second / 0.44704
    }
    
    /// Returns true if speed is zero
    pub fn is_zero(&self) -> bool {
        self.meters_per_second.abs() < f64::EPSILON
    }
    
    /// Returns true if speed is positive
    pub fn is_positive(&self) -> bool {
        self.meters_per_second > 0.0
    }
}

impl Default for Speed {
    fn default() -> Self {
        Self::from_knots(0.0)
    }
}

impl fmt::Display for Speed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.1} kts", self.knots())
    }
}

/// Represents distance measurements with conversion capabilities
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Distance {
    /// Distance in meters (base unit)
    meters: f64,
}

impl Distance {
    /// Creates a distance from meters
    pub fn from_meters_alt(meters: f64) -> Self {
        Self { meters }
    }

    /// Creates a distance from meters (alternative name)
    pub fn from_meters(meters: f64) -> Self {
        Self { meters }
    }

    /// Creates a distance from kilometers
    pub fn from_kilometers_alt(km: f64) -> Self {
        Self {
            meters: km * 1000.0,
        }
    }

    /// Creates a distance from kilometers (alternative name)
    pub fn from_kilometers(km: f64) -> Self {
        Self {
            meters: km * 1000.0,
        }
    }

    /// Creates a distance from nautical miles
    pub fn from_nautical_miles_alt(nm: f64) -> Self {
        Self {
            meters: nm * 1852.0, // 1 nautical mile = 1852 meters
        }
    }

    /// Creates a distance from nautical miles (alternative name)
    pub fn from_nautical_miles(nm: f64) -> Self {
        Self {
            meters: nm * 1852.0, // 1 nautical mile = 1852 meters
        }
    }

    /// Creates a distance from statute miles
    pub fn from_miles_alt(miles: f64) -> Self {
        Self {
            meters: miles * 1609.344, // 1 mile = 1609.344 meters
        }
    }

    /// Creates a distance from statute miles (alternative name)
    pub fn from_miles(miles: f64) -> Self {
        Self {
            meters: miles * 1609.344, // 1 mile = 1609.344 meters
        }
    }

    /// Creates a distance from feet
    pub fn from_feet(feet: f64) -> Self {
        Self {
            meters: feet * 0.3048, // 1 foot = 0.3048 meters
        }
    }
    
    /// Returns distance in meters
    pub fn meters(&self) -> f64 {
        self.meters
    }
    
    /// Returns distance in kilometers
    pub fn kilometers(&self) -> f64 {
        self.meters / 1000.0
    }
    
    /// Returns distance in nautical miles
    pub fn nautical_miles(&self) -> f64 {
        self.meters / 1852.0
    }
    
    /// Returns distance in statute miles
    pub fn miles(&self) -> f64 {
        self.meters / 1609.344
    }
    
    /// Returns distance in feet
    pub fn feet(&self) -> f64 {
        self.meters / 0.3048
    }
    
    /// Returns true if distance is zero
    pub fn is_zero(&self) -> bool {
        self.meters.abs() < f64::EPSILON
    }
    
    /// Returns true if distance is positive
    pub fn is_positive(&self) -> bool {
        self.meters > 0.0
    }
}

impl Default for Distance {
    fn default() -> Self {
        Self::from_meters(0.0)
    }
}

impl fmt::Display for Distance {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.meters < 1000.0 {
            write!(f, "{:.1} m", self.meters)
        } else if self.meters < 10000.0 {
            write!(f, "{:.2} km", self.kilometers())
        } else {
            write!(f, "{:.1} nm", self.nautical_miles())
        }
    }
}

/// Represents weight measurements with conversion capabilities
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Weight {
    /// Weight in kilograms (base unit)
    kilograms: f64,
}

impl Weight {
    /// Creates a weight from kilograms
    pub fn from_kilograms(kg: f64) -> Self {
        Self { kilograms: kg }
    }

    /// Creates a weight from metric tons
    pub fn from_metric_tons(tons: f64) -> Self {
        Self {
            kilograms: tons * 1000.0,
        }
    }

    /// Creates a weight from pounds
    pub fn from_pounds(lbs: f64) -> Self {
        Self {
            kilograms: lbs * 0.453592, // 1 pound = 0.453592 kg
        }
    }

    /// Creates a weight from short tons (US tons)
    pub fn from_short_tons(tons: f64) -> Self {
        Self {
            kilograms: tons * 907.185, // 1 short ton = 907.185 kg
        }
    }

    /// Creates a weight from long tons (Imperial tons)
    pub fn from_long_tons(tons: f64) -> Self {
        Self {
            kilograms: tons * 1016.05, // 1 long ton = 1016.05 kg
        }
    }
    
    /// Returns weight in kilograms
    pub fn kilograms(&self) -> f64 {
        self.kilograms
    }
    
    /// Returns weight in metric tons
    pub fn metric_tons(&self) -> f64 {
        self.kilograms / 1000.0
    }
    
    /// Returns weight in pounds
    pub fn pounds(&self) -> f64 {
        self.kilograms / 0.453592
    }
    
    /// Returns weight in short tons
    pub fn short_tons(&self) -> f64 {
        self.kilograms / 907.185
    }
    
    /// Returns weight in long tons
    pub fn long_tons(&self) -> f64 {
        self.kilograms / 1016.05
    }
}

impl Default for Weight {
    fn default() -> Self {
        Self::from_kilograms(0.0)
    }
}

impl fmt::Display for Weight {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.kilograms < 1000.0 {
            write!(f, "{:.1} kg", self.kilograms)
        } else {
            write!(f, "{:.1} t", self.metric_tons())
        }
    }
}

/// Represents displacement measurements for ships
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Displacement {
    /// Displacement in metric tons (base unit)
    metric_tons: f64,
}

impl Displacement {
    /// Creates a displacement from metric tons
    pub fn from_tons(tons: f64) -> Self {
        Self { metric_tons: tons }
    }

    /// Creates a displacement from long tons
    pub fn from_long_tons(tons: f64) -> Self {
        Self {
            metric_tons: tons * 1.01605, // 1 long ton = 1.01605 metric tons
        }
    }

    /// Creates a displacement from short tons
    pub fn from_short_tons(tons: f64) -> Self {
        Self {
            metric_tons: tons * 0.907185, // 1 short ton = 0.907185 metric tons
        }
    }
    
    /// Returns displacement in metric tons
    pub fn tons(&self) -> f64 {
        self.metric_tons
    }
    
    /// Returns displacement in long tons
    pub fn long_tons(&self) -> f64 {
        self.metric_tons / 1.01605
    }
    
    /// Returns displacement in short tons
    pub fn short_tons(&self) -> f64 {
        self.metric_tons / 0.907185
    }
    
    /// Returns displacement in kilograms
    pub fn kilograms(&self) -> f64 {
        self.metric_tons * 1000.0
    }
}

impl Default for Displacement {
    fn default() -> Self {
        Self::from_tons(0.0)
    }
}

impl fmt::Display for Displacement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.0} tons", self.tons())
    }
}

/// Represents angular measurements
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Angle {
    /// Angle in degrees (base unit)
    degrees: f64,
}

impl Angle {
    /// Creates an angle from degrees
    pub fn from_degrees(degrees: f64) -> Self {
        Self { degrees }
    }

    /// Creates an angle from radians
    pub fn from_radians(radians: f64) -> Self {
        Self {
            degrees: radians * 180.0 / std::f64::consts::PI,
        }
    }
    
    /// Returns angle in degrees
    pub fn degrees(&self) -> f64 {
        self.degrees
    }
    
    /// Returns angle in radians
    pub fn radians(&self) -> f64 {
        self.degrees * std::f64::consts::PI / 180.0
    }
    
    /// Normalizes angle to 0-360 degrees
    pub fn normalize(&self) -> Self {
        Self {
            degrees: self.degrees.rem_euclid(360.0),
        }
    }
    
    /// Returns the difference between two angles (shortest path)
    pub fn difference(&self, other: &Angle) -> Self {
        let diff = (other.degrees - self.degrees).rem_euclid(360.0);
        if diff > 180.0 {
            Self::from_degrees(diff - 360.0)
        } else {
            Self::from_degrees(diff)
        }
    }
}

impl fmt::Display for Angle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:.1}°", self.degrees)
    }
}

/// Represents pressure measurements
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Pressure {
    /// Pressure in pascals (base unit)
    pascals: f64,
}

impl Pressure {
    /// Creates pressure from pascals
    pub fn from_pascals(pa: f64) -> Self {
        Self { pascals: pa }
    }

    /// Creates pressure from kilopascals
    pub fn from_kilopascals(kpa: f64) -> Self {
        Self {
            pascals: kpa * 1000.0,
        }
    }

    /// Creates pressure from bar
    pub fn from_bar(bar: f64) -> Self {
        Self {
            pascals: bar * 100000.0, // 1 bar = 100,000 Pa
        }
    }

    /// Creates pressure from PSI (pounds per square inch)
    pub fn from_psi(psi: f64) -> Self {
        Self {
            pascals: psi * 6894.76, // 1 PSI = 6894.76 Pa
        }
    }
    
    /// Returns pressure in pascals
    pub fn pascals(&self) -> f64 {
        self.pascals
    }
    
    /// Returns pressure in kilopascals
    pub fn kilopascals(&self) -> f64 {
        self.pascals / 1000.0
    }
    
    /// Returns pressure in bar
    pub fn bar(&self) -> f64 {
        self.pascals / 100000.0
    }
    
    /// Returns pressure in PSI
    pub fn psi(&self) -> f64 {
        self.pascals / 6894.76
    }
}

impl fmt::Display for Pressure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.pascals < 10000.0 {
            write!(f, "{:.1} Pa", self.pascals)
        } else if self.pascals < 1000000.0 {
            write!(f, "{:.1} kPa", self.kilopascals())
        } else {
            write!(f, "{:.2} bar", self.bar())
        }
    }
}
