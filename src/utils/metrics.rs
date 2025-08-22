//! Metric utilities.

/// Convert knots to meters per second
pub fn knots_to_ms(knots: f64) -> f64 {
    knots * 0.514444
}

/// Convert meters per second to knots
pub fn ms_to_knots(ms: f64) -> f64 {
    ms / 0.514444
}

/// Convert nautical miles to meters
pub fn nautical_miles_to_meters(nm: f64) -> f64 {
    nm * 1852.0
}

/// Convert meters to nautical miles
pub fn meters_to_nautical_miles(m: f64) -> f64 {
    m / 1852.0
}
