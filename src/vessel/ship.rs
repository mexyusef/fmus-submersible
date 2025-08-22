//! Ship implementation.
//!
//! This module contains the implementation of surface ships,
//! including aircraft carriers, destroyers, frigates, and cruisers.

use std::collections::HashSet;
use derive_builder::Builder;
use serde::{Serialize, Deserialize};
use uuid::Uuid;
use chrono::{NaiveDate, Datelike};

use crate::data::countries::Country;
use crate::physics::{Position3D, Orientation, Velocity3D};
use crate::systems::{
    propulsion::{PropulsionSystem, PropulsionType},
    power::PowerPlant,
    hull::Hull,
    sensors::SensorSuite,
    weapons::WeaponSystem,
    communications::CommunicationSystem,
    life_support::LifeSupportSystem,
    automation::{AutomationLevel, AutomationSystem},
};
use crate::vessel::{Vessel, VesselType, ShipType, OperationalStatus};
use crate::vessel::vessel::{Speed, Endurance, CrewComplement, StealthProfile, MaintenanceSchedule};

/// Surface ship vessel type
#[derive(Debug, Clone, Builder, Serialize, Deserialize)]
#[builder(pattern = "owned", setter(into))]
pub struct Ship {
    /// Base vessel properties
    #[builder(setter(custom))]
    pub vessel: Vessel,
    
    /// Ship type (carrier, destroyer, etc.)
    #[builder(default = "ShipType::Frigate")]
    pub ship_type: ShipType,
    
    /// Draft in meters (depth below waterline)
    #[builder(default = "0.0")]
    pub draft_m: f64,
    
    /// Height above waterline in meters
    #[builder(default = "0.0")]
    pub height_m: f64,
    
    /// Beam (width) in meters
    #[builder(default = "0.0")]
    pub beam_m: f64,
    
    /// Maximum sustained speed in knots
    #[builder(default = "0.0")]
    pub max_sustained_speed_knots: f64,
    
    /// Maximum sprint speed in knots
    #[builder(default = "0.0")]
    pub max_sprint_speed_knots: f64,
    
    /// Range at economical speed in nautical miles
    #[builder(default = "0")]
    pub range_nm: u32,
    
    /// Number of main guns
    #[builder(default = "0")]
    pub main_guns: u32,
    
    /// Main gun caliber in mm
    #[builder(default = "0")]
    pub main_gun_caliber_mm: u32,
    
    /// Number of missile cells or launchers
    #[builder(default = "0")]
    pub missile_cells: u32,
    
    /// Number of aircraft (if carrier or has flight deck)
    #[builder(default = "0")]
    pub aircraft_capacity: u32,
    
    /// Number of helicopters
    #[builder(default = "0")]
    pub helicopter_capacity: u32,
    
    /// Number of crew
    #[builder(default = "0")]
    pub crew_count: u32,
    
    /// Number of officers
    #[builder(default = "0")]
    pub officer_count: u32,
    
    /// Number of enlisted personnel
    #[builder(default = "0")]
    pub enlisted_count: u32,
    
    /// Maximum endurance in days
    #[builder(default = "0")]
    pub max_endurance_days: u32,
    
    /// Has flight deck
    #[builder(default = "false")]
    pub has_flight_deck: bool,
    
    /// Has hangar
    #[builder(default = "false")]
    pub has_hangar: bool,
    
    /// Has nuclear propulsion
    #[builder(default = "false")]
    pub has_nuclear_propulsion: bool,
    
    /// Has sonar dome
    #[builder(default = "false")]
    pub has_sonar_dome: bool,
    
    /// Has AEGIS combat system
    #[builder(default = "false")]
    pub has_aegis: bool,
    
    /// Has ballistic missile defense capability
    #[builder(default = "false")]
    pub has_bmd: bool,
}

impl ShipBuilder {
    /// Set the vessel properties
    pub fn vessel_type(mut self, ship_type: ShipType) -> Self {
        let vessel_type = VesselType::Ship(ship_type);
        if let Some(mut vessel) = self.vessel {
            vessel.vessel_type = vessel_type;
            self.vessel = Some(vessel);
            self
        } else {
            let vessel = Vessel::builder()
                .name("Unknown".to_string())
                .country(Country::UnitedStates)
                .vessel_type(vessel_type)
                .length_m(150.0)
                .displacement_tons(8000u32)
                .build()
                .unwrap();
            self.vessel = Some(vessel);
            self
        }
    }

    /// Set the vessel name
    pub fn name<T: Into<String>>(mut self, name: T) -> Self {
        let name = name.into();
        if let Some(mut vessel) = self.vessel {
            vessel.name = name;
            self.vessel = Some(vessel);
            self
        } else {
            let vessel = Vessel::builder()
                .name(name)
                .country(Country::UnitedStates)
                .vessel_type(VesselType::Ship(ShipType::Frigate))
                .length_m(150.0)
                .displacement_tons(8000u32)
                .build()
                .unwrap();
            self.vessel = Some(vessel);
            self
        }
    }
    
    /// Set the vessel class
    pub fn class<T: Into<String>>(mut self, class: T) -> Self {
        let class = Some(class.into());
        if let Some(mut vessel) = self.vessel {
            vessel.class = class;
            self.vessel = Some(vessel);
            self
        } else {
            let vessel = Vessel::builder()
                .name("Unknown".to_string())
                .country(Country::UnitedStates)
                .vessel_type(VesselType::Ship(ShipType::Frigate))
                .class(class)
                .length_m(150.0)
                .displacement_tons(8000u32)
                .build()
                .unwrap();
            self.vessel = Some(vessel);
            self
        }
    }
    
    /// Set the vessel country
    pub fn country(mut self, country: Country) -> Self {
        if let Some(mut vessel) = self.vessel {
            vessel.country = country;
            self.vessel = Some(vessel);
            self
        } else {
            let vessel = Vessel::builder()
                .name("Unknown".to_string())
                .country(country)
                .vessel_type(VesselType::Ship(ShipType::Frigate))
                .length_m(150.0)
                .displacement_tons(8000u32)
                .build()
                .unwrap();
            self.vessel = Some(vessel);
            self
        }
    }
    
    /// Set the vessel length
    pub fn length_m<T: Into<f64>>(mut self, length_m: T) -> Self {
        let length = length_m.into();
        if let Some(mut vessel) = self.vessel {
            vessel.length_m = length;
            self.vessel = Some(vessel);
            self
        } else {
            let vessel = Vessel::builder()
                .name("Unknown".to_string())
                .country(Country::UnitedStates)
                .vessel_type(VesselType::Ship(ShipType::Frigate))
                .length_m(length)
                .displacement_tons(8000u32)
                .build()
                .unwrap();
            self.vessel = Some(vessel);
            self
        }
    }
    
    /// Set the vessel displacement
    pub fn displacement_tons<T: Into<u32>>(mut self, displacement: T) -> Self {
        let displacement = displacement.into();
        if let Some(mut vessel) = self.vessel {
            vessel.displacement_tons = displacement;
            self.vessel = Some(vessel);
            self
        } else {
            let vessel = Vessel::builder()
                .name("Unknown".to_string())
                .country(Country::UnitedStates)
                .vessel_type(VesselType::Ship(ShipType::Frigate))
                .length_m(150.0)
                .displacement_tons(displacement)
                .build()
                .unwrap();
            self.vessel = Some(vessel);
            self
        }
    }
    
    /// Set the vessel maximum speed
    pub fn max_speed_knots<T: Into<f64>>(mut self, max_speed: T) -> Self {
        let max_speed = max_speed.into();
        if let Some(mut vessel) = self.vessel {
            vessel.max_speed_knots = Speed {
                surface: max_speed,
                submerged: 0.0, // Ships don't operate submerged
            };
            self.vessel = Some(vessel);
            self
        } else {
            let vessel = Vessel::builder()
                .name("Unknown".to_string())
                .country(Country::UnitedStates)
                .vessel_type(VesselType::Ship(ShipType::Frigate))
                .length_m(150.0)
                .displacement_tons(8000u32)
                .max_speed_knots(Speed {
                    surface: max_speed,
                    submerged: 0.0,
                })
                .build()
                .unwrap();
            self.vessel = Some(vessel);
            self
        }
    }
}

impl Ship {
    /// Create a new ship builder
    pub fn builder() -> ShipBuilder {
        let vessel = Vessel::builder()
            .name("Unknown".to_string())
            .country(Country::UnitedStates)
            .vessel_type(VesselType::Ship(ShipType::Frigate))
            .length_m(150.0)
            .displacement_tons(8000u32)
            .build()
            .unwrap();

        let mut builder = ShipBuilder::default();
        builder.vessel = Some(vessel);
        builder
    }
    
    /// Create an aircraft carrier
    pub fn carrier(name: impl Into<String>, country: Country, class: impl Into<String>) -> Self {
        let cv_type = if country == Country::UnitedStates {
            ShipType::AircraftCarrierNuclear // US carriers are nuclear
        } else {
            ShipType::AircraftCarrier
        };
        
        let has_nuclear = country == Country::UnitedStates 
            || country == Country::France; // France also has nuclear carriers
            
        Self::builder()
            .name(name)
            .country(country)
            .vessel_type(cv_type)
            .class(class)
            .has_nuclear_propulsion(has_nuclear)
            .displacement_tons(100000u32)
            .length_m(330.0)
            .beam_m(76.0)
            .max_speed_knots(30.0)
            .has_flight_deck(true)
            .has_hangar(true)
            .aircraft_capacity(75u32)
            .helicopter_capacity(5u32)
            .build()
            .unwrap()
    }
    
    /// Create a destroyer
    pub fn destroyer(name: impl Into<String>, country: Country, class: impl Into<String>) -> Self {
        let has_aegis = country == Country::UnitedStates 
            || country == Country::Japan 
            || country == Country::SouthKorea
            || country == Country::Australia
            || country == Country::Spain;
            
        Self::builder()
            .name(name)
            .country(country)
            .vessel_type(ShipType::Destroyer)
            .class(class)
            .displacement_tons(9000u32)
            .length_m(155.0)
            .beam_m(20.0)
            .draft_m(6.5)
            .max_speed_knots(30.0)
            .main_guns(1u32)
            .main_gun_caliber_mm(127u32)
            .missile_cells(96u32)
            .has_sonar_dome(true)
            .has_flight_deck(true)
            .has_hangar(true)
            .helicopter_capacity(2u32)
            .has_aegis(has_aegis)
            .build()
            .unwrap()
    }
    
    /// Create a frigate
    pub fn frigate(name: impl Into<String>, country: Country, class: impl Into<String>) -> Self {
        Self::builder()
            .name(name)
            .country(country)
            .vessel_type(ShipType::Frigate)
            .class(class)
            .displacement_tons(4500u32)
            .length_m(140.0)
            .beam_m(16.0)
            .draft_m(5.0)
            .max_speed_knots(28.0)
            .main_guns(1u32)
            .main_gun_caliber_mm(76u32)
            .missile_cells(32u32)
            .has_sonar_dome(true)
            .has_flight_deck(true)
            .has_hangar(true)
            .helicopter_capacity(1u32)
            .build()
            .unwrap()
    }
    
    /// Create a cruiser
    pub fn cruiser(name: impl Into<String>, country: Country, class: impl Into<String>) -> Self {
        Self::builder()
            .name(name)
            .country(country)
            .vessel_type(ShipType::Cruiser)
            .class(class)
            .displacement_tons(10000u32)
            .length_m(173.0)
            .beam_m(17.0)
            .draft_m(10.0)
            .max_speed_knots(32.0)
            .main_guns(2u32)
            .main_gun_caliber_mm(127u32)
            .missile_cells(122u32)
            .has_sonar_dome(true)
            .has_flight_deck(true)
            .has_hangar(true)
            .helicopter_capacity(2u32)
            .has_aegis(country == Country::UnitedStates)
            .has_bmd(country == Country::UnitedStates)
            .build()
            .unwrap()
    }
    
    /// Get the ship type as a string
    pub fn type_name(&self) -> &str {
        match self.vessel.vessel_type {
            VesselType::Ship(ref ship_type) => match ship_type {
                ShipType::AircraftCarrier => "CV",
                ShipType::AircraftCarrierNuclear => "CVN",
                ShipType::Destroyer => "DDG",
                ShipType::Frigate => "FFG",
                ShipType::Cruiser => "CG",
                ShipType::Corvette => "FS",
                ShipType::PatrolBoat => "PC",
                ShipType::LandingPlatformDock => "LPD",
                ShipType::LandingHelicopterDock => "LHD",
                ShipType::Submarine => "SS", // This should not happen
                ShipType::Research => "AGS",
                ShipType::AmphibiousAssault => "LHA",
                ShipType::Custom(ref name) => name,
            },
            _ => "Unknown",
        }
    }
    
    /// Get the full name including class and designation
    pub fn full_name(&self) -> String {
        let prefix = self.vessel.country.vessel_prefix();
        
        match (&self.vessel.designation, &self.vessel.class) {
            (Some(designation), Some(class)) => {
                format!("{} {} ({} class)", prefix, designation, class)
            }
            (Some(designation), None) => {
                format!("{} {}", prefix, designation)
            }
            (None, Some(class)) => {
                format!("{} {} class {}", prefix, class, self.vessel.name)
            }
            (None, None) => {
                format!("{} {}", prefix, self.vessel.name)
            }
        }
    }
    
    /// Get the crew complement
    pub fn crew_complement(&self) -> CrewComplement {
        let officer_count = if self.officer_count > 0 {
            self.officer_count
        } else {
            // Approximate officers as 15% of total crew
            (self.crew_count as f64 * 0.15) as u32
        };
        
        let enlisted_count = if self.enlisted_count > 0 {
            self.enlisted_count
        } else {
            // Remainder are enlisted
            self.crew_count - officer_count
        };
        
        CrewComplement {
            officers: officer_count,
            enlisted: enlisted_count,
            special: 0, // Ships typically don't have permanent special forces
        }
    }
    
    /// Calculate the radar cross-section (RCS) in square meters
    /// Lower values indicate stealthier ships
    pub fn radar_cross_section(&self) -> f64 {
        // Base RCS depends on ship type and size
        let base_rcs = match self.vessel.vessel_type {
            VesselType::Ship(ShipType::AircraftCarrier) | 
            VesselType::Ship(ShipType::AircraftCarrierNuclear) => 
                self.vessel.displacement_tons as f64 * 0.1, // Carriers have massive RCS
                
            VesselType::Ship(ShipType::Destroyer) => {
                if self.vessel.commission_date.map_or(false, |date| {
                    date.year() >= 2000 // Modern destroyers have stealth features
                }) {
                    self.vessel.displacement_tons as f64 * 0.01
                } else {
                    self.vessel.displacement_tons as f64 * 0.05
                }
            },
            
            VesselType::Ship(ShipType::Frigate) => {
                if self.vessel.commission_date.map_or(false, |date| {
                    date.year() >= 2010 // Very modern frigates have advanced stealth
                }) {
                    self.vessel.displacement_tons as f64 * 0.005
                } else {
                    self.vessel.displacement_tons as f64 * 0.03
                }
            },
            
            _ => self.vessel.displacement_tons as f64 * 0.04,
        };
        
        // Adjust for stealth features based on country and era
        let stealth_multiplier = match self.vessel.country {
            Country::UnitedStates => {
                if self.vessel.commission_date.map_or(false, |date| date.year() >= 2015) {
                    0.3 // Very modern US ships have excellent stealth
                } else if self.vessel.commission_date.map_or(false, |date| date.year() >= 1990) {
                    0.6 // Modern US ships have good stealth
                } else {
                    1.0 // Older US ships have standard RCS
                }
            },
            Country::China => {
                if self.vessel.commission_date.map_or(false, |date| date.year() >= 2018) {
                    0.4 // Very modern Chinese ships have good stealth
                } else {
                    0.8 // Less modern Chinese ships have moderate stealth
                }
            },
            _ => 1.0, // Default multiplier for other countries
        };
        
        base_rcs * stealth_multiplier
    }
    
    /// Get the maximum speed in knots
    pub fn max_speed(&self) -> f64 {
        self.max_sprint_speed_knots.max(self.vessel.max_speed_knots.surface)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    
    #[test]
    fn test_ship_builder() {
        let ship = Ship::builder()
            .name("Arleigh Burke")
            .vessel_type(ShipType::Destroyer)
            .country(Country::UnitedStates)
            .class("Arleigh Burke")
            .build()
            .unwrap();
        
        assert_eq!(ship.vessel.name, "Arleigh Burke");
        assert_eq!(ship.vessel.country, Country::UnitedStates);
        
        if let VesselType::Ship(ship_type) = ship.vessel.vessel_type {
            assert_eq!(ship_type, ShipType::Destroyer);
        } else {
            panic!("Wrong vessel type");
        }
    }
    
    #[test]
    fn test_ship_factory_methods() {
        let carrier = Ship::carrier("Nimitz", Country::UnitedStates, "Nimitz");
        let destroyer = Ship::destroyer("Arleigh Burke", Country::UnitedStates, "Arleigh Burke");
        let frigate = Ship::frigate("Oliver Hazard Perry", Country::UnitedStates, "Oliver Hazard Perry");
        let cruiser = Ship::cruiser("Ticonderoga", Country::UnitedStates, "Ticonderoga");
        
        // Test carrier
        assert!(carrier.has_nuclear_propulsion);
        assert!(carrier.has_flight_deck);
        assert!(carrier.aircraft_capacity > 0);
        assert_eq!(carrier.type_name(), "CVN");
        
        // Test destroyer
        assert!(destroyer.has_sonar_dome);
        assert!(destroyer.missile_cells > 0);
        assert_eq!(destroyer.type_name(), "DDG");
        
        // Test frigate
        assert!(frigate.has_flight_deck);
        assert!(frigate.helicopter_capacity > 0);
        assert_eq!(frigate.type_name(), "FFG");
        
        // Test cruiser
        assert!(cruiser.has_aegis);
        assert!(cruiser.has_bmd);
        assert_eq!(cruiser.type_name(), "CG");
    }
    
    #[test]
    fn test_ship_stealth() {
        let mut modern_destroyer = Ship::destroyer("Zumwalt", Country::UnitedStates, "Zumwalt");
        modern_destroyer.vessel.commission_date = Some(NaiveDate::from_ymd_opt(2016, 10, 15).unwrap());
        
        let mut older_destroyer = Ship::destroyer("Arleigh Burke", Country::UnitedStates, "Arleigh Burke");
        older_destroyer.vessel.commission_date = Some(NaiveDate::from_ymd_opt(1991, 7, 4).unwrap());
        
        // Modern destroyer should have lower RCS (stealthier)
        assert!(modern_destroyer.radar_cross_section() < older_destroyer.radar_cross_section());
        
        // Carrier should have much larger RCS than destroyer
        let carrier = Ship::carrier("Nimitz", Country::UnitedStates, "Nimitz");
        assert!(carrier.radar_cross_section() > modern_destroyer.radar_cross_section());
    }
} 