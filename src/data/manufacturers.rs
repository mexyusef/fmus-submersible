//! Vessel and equipment manufacturers database.
//!
//! This module contains information about shipbuilders, defense contractors,
//! and equipment manufacturers for underwater vessels.

use serde::{Serialize, Deserialize};
use crate::data::countries::Country;

/// Vessel or equipment manufacturer
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manufacturer {
    /// Manufacturer name
    pub name: String,
    
    /// Country of origin
    pub country: Country,
    
    /// Manufacturer type
    pub manufacturer_type: ManufacturerType,
    
    /// Specializations
    pub specializations: Vec<Specialization>,
    
    /// Founded year
    pub founded_year: Option<u16>,
    
    /// Current status
    pub status: ManufacturerStatus,
}

/// Types of manufacturers
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ManufacturerType {
    /// Shipyard/shipbuilder
    Shipyard,
    
    /// Defense contractor
    DefenseContractor,
    
    /// Equipment manufacturer
    EquipmentManufacturer,
    
    /// Engine manufacturer
    EngineManufacturer,
    
    /// Electronics manufacturer
    ElectronicsManufacturer,
    
    /// Weapons manufacturer
    WeaponsManufacturer,
}

/// Manufacturer specializations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Specialization {
    /// Nuclear submarines
    NuclearSubmarines,
    
    /// Conventional submarines
    ConventionalSubmarines,
    
    /// Surface warships
    SurfaceWarships,
    
    /// Propulsion systems
    PropulsionSystems,
    
    /// Sonar systems
    SonarSystems,
    
    /// Combat systems
    CombatSystems,
    
    /// Navigation systems
    NavigationSystems,
    
    /// Communication systems
    CommunicationSystems,
    
    /// Torpedoes
    Torpedoes,
    
    /// Missiles
    Missiles,
    
    /// Custom specialization
    Custom(String),
}

/// Manufacturer operational status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ManufacturerStatus {
    /// Currently active
    Active,
    
    /// Merged with another company
    Merged(String),
    
    /// Acquired by another company
    Acquired(String),
    
    /// Defunct/closed
    Defunct,
    
    /// Renamed
    Renamed(String),
}

/// Database of manufacturers
pub struct ManufacturerDatabase {
    manufacturers: Vec<Manufacturer>,
}

impl ManufacturerDatabase {
    /// Create a new manufacturer database with default entries
    pub fn new() -> Self {
        let mut db = Self {
            manufacturers: Vec::new(),
        };
        
        db.add_default_manufacturers();
        db
    }
    
    /// Add default manufacturers to the database
    fn add_default_manufacturers(&mut self) {
        // US Manufacturers
        self.manufacturers.extend(vec![
            Manufacturer {
                name: "General Dynamics Electric Boat".to_string(),
                country: Country::UnitedStates,
                manufacturer_type: ManufacturerType::Shipyard,
                specializations: vec![Specialization::NuclearSubmarines],
                founded_year: Some(1899),
                status: ManufacturerStatus::Active,
            },
            Manufacturer {
                name: "Newport News Shipbuilding".to_string(),
                country: Country::UnitedStates,
                manufacturer_type: ManufacturerType::Shipyard,
                specializations: vec![Specialization::NuclearSubmarines, Specialization::SurfaceWarships],
                founded_year: Some(1886),
                status: ManufacturerStatus::Active,
            },
            Manufacturer {
                name: "Raytheon".to_string(),
                country: Country::UnitedStates,
                manufacturer_type: ManufacturerType::DefenseContractor,
                specializations: vec![Specialization::SonarSystems, Specialization::CombatSystems, Specialization::Missiles],
                founded_year: Some(1922),
                status: ManufacturerStatus::Active,
            },
            Manufacturer {
                name: "Lockheed Martin".to_string(),
                country: Country::UnitedStates,
                manufacturer_type: ManufacturerType::DefenseContractor,
                specializations: vec![Specialization::CombatSystems, Specialization::NavigationSystems],
                founded_year: Some(1995),
                status: ManufacturerStatus::Active,
            },
        ]);
        
        // Russian Manufacturers
        self.manufacturers.extend(vec![
            Manufacturer {
                name: "Sevmash".to_string(),
                country: Country::Russia,
                manufacturer_type: ManufacturerType::Shipyard,
                specializations: vec![Specialization::NuclearSubmarines, Specialization::SurfaceWarships],
                founded_year: Some(1939),
                status: ManufacturerStatus::Active,
            },
            Manufacturer {
                name: "Admiralty Shipyards".to_string(),
                country: Country::Russia,
                manufacturer_type: ManufacturerType::Shipyard,
                specializations: vec![Specialization::ConventionalSubmarines, Specialization::SurfaceWarships],
                founded_year: Some(1856),
                status: ManufacturerStatus::Active,
            },
        ]);
        
        // German Manufacturers
        self.manufacturers.extend(vec![
            Manufacturer {
                name: "ThyssenKrupp Marine Systems".to_string(),
                country: Country::Germany,
                manufacturer_type: ManufacturerType::Shipyard,
                specializations: vec![Specialization::ConventionalSubmarines, Specialization::SurfaceWarships],
                founded_year: Some(2005),
                status: ManufacturerStatus::Active,
            },
            Manufacturer {
                name: "Atlas Elektronik".to_string(),
                country: Country::Germany,
                manufacturer_type: ManufacturerType::ElectronicsManufacturer,
                specializations: vec![Specialization::SonarSystems, Specialization::NavigationSystems, Specialization::Torpedoes],
                founded_year: Some(1902),
                status: ManufacturerStatus::Active,
            },
        ]);
        
        // French Manufacturers
        self.manufacturers.extend(vec![
            Manufacturer {
                name: "Naval Group".to_string(),
                country: Country::France,
                manufacturer_type: ManufacturerType::Shipyard,
                specializations: vec![Specialization::NuclearSubmarines, Specialization::ConventionalSubmarines, Specialization::SurfaceWarships],
                founded_year: Some(2017),
                status: ManufacturerStatus::Active,
            },
            Manufacturer {
                name: "Thales".to_string(),
                country: Country::France,
                manufacturer_type: ManufacturerType::ElectronicsManufacturer,
                specializations: vec![Specialization::SonarSystems, Specialization::CombatSystems, Specialization::NavigationSystems],
                founded_year: Some(2000),
                status: ManufacturerStatus::Active,
            },
        ]);
        
        // British Manufacturers
        self.manufacturers.extend(vec![
            Manufacturer {
                name: "BAE Systems".to_string(),
                country: Country::UnitedKingdom,
                manufacturer_type: ManufacturerType::DefenseContractor,
                specializations: vec![Specialization::NuclearSubmarines, Specialization::SurfaceWarships, Specialization::CombatSystems],
                founded_year: Some(1999),
                status: ManufacturerStatus::Active,
            },
            Manufacturer {
                name: "Rolls-Royce".to_string(),
                country: Country::UnitedKingdom,
                manufacturer_type: ManufacturerType::EngineManufacturer,
                specializations: vec![Specialization::PropulsionSystems],
                founded_year: Some(1906),
                status: ManufacturerStatus::Active,
            },
        ]);
        
        // Chinese Manufacturers
        self.manufacturers.extend(vec![
            Manufacturer {
                name: "China Shipbuilding Industry Corporation".to_string(),
                country: Country::China,
                manufacturer_type: ManufacturerType::Shipyard,
                specializations: vec![Specialization::NuclearSubmarines, Specialization::ConventionalSubmarines, Specialization::SurfaceWarships],
                founded_year: Some(1999),
                status: ManufacturerStatus::Active,
            },
            Manufacturer {
                name: "Jiangnan Shipyard".to_string(),
                country: Country::China,
                manufacturer_type: ManufacturerType::Shipyard,
                specializations: vec![Specialization::SurfaceWarships, Specialization::ConventionalSubmarines],
                founded_year: Some(1865),
                status: ManufacturerStatus::Active,
            },
        ]);
        
        // Japanese Manufacturers
        self.manufacturers.extend(vec![
            Manufacturer {
                name: "Mitsubishi Heavy Industries".to_string(),
                country: Country::Japan,
                manufacturer_type: ManufacturerType::Shipyard,
                specializations: vec![Specialization::ConventionalSubmarines, Specialization::SurfaceWarships],
                founded_year: Some(1884),
                status: ManufacturerStatus::Active,
            },
            Manufacturer {
                name: "Kawasaki Heavy Industries".to_string(),
                country: Country::Japan,
                manufacturer_type: ManufacturerType::Shipyard,
                specializations: vec![Specialization::ConventionalSubmarines],
                founded_year: Some(1896),
                status: ManufacturerStatus::Active,
            },
        ]);
    }
    
    /// Get all manufacturers
    pub fn get_all(&self) -> &[Manufacturer] {
        &self.manufacturers
    }
    
    /// Get manufacturers by country
    pub fn get_by_country(&self, country: Country) -> Vec<&Manufacturer> {
        self.manufacturers.iter()
            .filter(|m| m.country == country)
            .collect()
    }
    
    /// Get manufacturers by type
    pub fn get_by_type(&self, manufacturer_type: ManufacturerType) -> Vec<&Manufacturer> {
        self.manufacturers.iter()
            .filter(|m| m.manufacturer_type == manufacturer_type)
            .collect()
    }
    
    /// Get manufacturers by specialization
    pub fn get_by_specialization(&self, specialization: Specialization) -> Vec<&Manufacturer> {
        self.manufacturers.iter()
            .filter(|m| m.specializations.contains(&specialization))
            .collect()
    }
    
    /// Find manufacturer by name
    pub fn find_by_name(&self, name: &str) -> Option<&Manufacturer> {
        self.manufacturers.iter()
            .find(|m| m.name.to_lowercase().contains(&name.to_lowercase()))
    }
    
    /// Get active manufacturers only
    pub fn get_active(&self) -> Vec<&Manufacturer> {
        self.manufacturers.iter()
            .filter(|m| m.status == ManufacturerStatus::Active)
            .collect()
    }
}

impl Default for ManufacturerDatabase {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_manufacturer_database() {
        let db = ManufacturerDatabase::new();
        
        assert!(!db.get_all().is_empty());
        
        let us_manufacturers = db.get_by_country(Country::UnitedStates);
        assert!(!us_manufacturers.is_empty());
        
        let shipyards = db.get_by_type(ManufacturerType::Shipyard);
        assert!(!shipyards.is_empty());
        
        let nuclear_sub_builders = db.get_by_specialization(Specialization::NuclearSubmarines);
        assert!(!nuclear_sub_builders.is_empty());
    }
    
    #[test]
    fn test_find_manufacturer() {
        let db = ManufacturerDatabase::new();
        
        let electric_boat = db.find_by_name("Electric Boat");
        assert!(electric_boat.is_some());
        assert_eq!(electric_boat.unwrap().country, Country::UnitedStates);
    }
}
