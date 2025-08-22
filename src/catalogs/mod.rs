//! Vessel catalogs for different countries.

use serde::{Serialize, Deserialize};
use crate::data::countries::Country;

/// Vessel catalog entry
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VesselCatalogEntry {
    pub name: String,
    pub country: Country,
    pub vessel_type: String,
    pub displacement_tons: f64,
}

/// Vessel catalog
pub struct VesselCatalog {
    entries: Vec<VesselCatalogEntry>,
}

impl VesselCatalog {
    pub fn new() -> Self {
        Self {
            entries: vec![
                VesselCatalogEntry {
                    name: "Virginia Class".to_string(),
                    country: Country::UnitedStates,
                    vessel_type: "SSN".to_string(),
                    displacement_tons: 7800.0,
                },
            ],
        }
    }
    
    pub fn get_all(&self) -> &[VesselCatalogEntry] {
        &self.entries
    }
}

impl Default for VesselCatalog {
    fn default() -> Self {
        Self::new()
    }
}
