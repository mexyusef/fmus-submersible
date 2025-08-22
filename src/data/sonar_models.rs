//! Sonar models database.

use serde::{Serialize, Deserialize};
use crate::data::countries::Country;

/// Sonar model entry
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SonarModel {
    pub name: String,
    pub country: Country,
    pub sonar_type: String,
    pub frequency_range: (f64, f64),
}

/// Sonar models database
pub struct SonarDatabase {
    models: Vec<SonarModel>,
}

impl SonarDatabase {
    pub fn new() -> Self {
        Self {
            models: vec![
                SonarModel {
                    name: "AN/BQQ-10".to_string(),
                    country: Country::UnitedStates,
                    sonar_type: "Passive".to_string(),
                    frequency_range: (10.0, 10000.0),
                },
            ],
        }
    }
    
    pub fn get_all(&self) -> &[SonarModel] {
        &self.models
    }
}

impl Default for SonarDatabase {
    fn default() -> Self {
        Self::new()
    }
}
