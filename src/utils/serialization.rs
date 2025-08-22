//! Serialization utilities.

use serde::{Serialize, Deserialize};
use std::fs::File;
use std::io::{Read, Write};

/// Serialize an object to JSON
pub fn to_json<T: Serialize>(obj: &T) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(obj)
}

/// Deserialize an object from JSON
pub fn from_json<T: for<'de> Deserialize<'de>>(json: &str) -> Result<T, serde_json::Error> {
    serde_json::from_str(json)
}

/// Save an object to a JSON file
pub fn save_to_file<T: Serialize>(obj: &T, filename: &str) -> Result<(), Box<dyn std::error::Error>> {
    let json = to_json(obj)?;
    let mut file = File::create(filename)?;
    file.write_all(json.as_bytes())?;
    Ok(())
}

/// Load an object from a JSON file
pub fn load_from_file<T: for<'de> Deserialize<'de>>(filename: &str) -> Result<T, Box<dyn std::error::Error>> {
    let mut file = File::open(filename)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let obj = from_json(&contents)?;
    Ok(obj)
}
