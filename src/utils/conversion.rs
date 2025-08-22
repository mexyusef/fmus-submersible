//! Unit conversion utilities.

/// Convert Celsius to Fahrenheit
pub fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

/// Convert Fahrenheit to Celsius
pub fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

/// Convert feet to meters
pub fn feet_to_meters(feet: f64) -> f64 {
    feet * 0.3048
}

/// Convert meters to feet
pub fn meters_to_feet(meters: f64) -> f64 {
    meters / 0.3048
}
