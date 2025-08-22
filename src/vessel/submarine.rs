//! Submarine implementation.
//!
//! This module contains the implementation of submarine vessels,
//! including ballistic missile submarines (SSBNs), attack submarines (SSNs),
//! and diesel-electric submarines (SSKs).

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
use crate::vessel::{Vessel, VesselType, SubmarineType, OperationalStatus};
use crate::vessel::vessel::{Speed, Endurance, CrewComplement, StealthProfile, MaintenanceSchedule};

/// Submarine vessel type
#[derive(Debug, Clone, Builder, Serialize, Deserialize)]
#[builder(pattern = "owned", setter(into))]
pub struct Submarine {
    /// Base vessel properties
    #[builder(setter(custom))]
    pub vessel: Vessel,
    
    /// Submarine type (ballistic missile, attack, etc.)
    #[builder(default = "SubmarineType::AttackDiesel")]
    pub submarine_type: SubmarineType,
    
    /// Maximum diving depth in meters
    #[builder(default = "Option::None")]
    pub max_diving_depth_m: Option<u32>,
    
    /// Maximum safe operating depth in meters
    #[builder(default = "Option::None")]
    pub max_operating_depth_m: Option<u32>,
    
    /// Test depth in meters
    #[builder(default = "Option::None")]
    pub test_depth_m: Option<u32>,
    
    /// Crush depth in meters
    #[builder(default = "Option::None")]
    pub crush_depth_m: Option<u32>,
    
    /// Number of torpedo tubes
    #[builder(default = "0")]
    pub torpedo_tubes: u32,
    
    /// Number of missile tubes
    #[builder(default = "0")]
    pub missile_tubes: u32,
    
    /// Number of vertical launch tubes
    #[builder(default = "0")]
    pub vertical_launch_tubes: u32,
    
    /// Maximum number of torpedoes
    #[builder(default = "0")]
    pub max_torpedoes: u32,
    
    /// Maximum number of missiles
    #[builder(default = "0")]
    pub max_missiles: u32,
    
    /// Maximum sustained speed in knots (submerged)
    #[builder(default = "0.0")]
    pub max_sustained_speed_knots: f64,
    
    /// Maximum sprint speed in knots (submerged)
    #[builder(default = "0.0")]
    pub max_sprint_speed_knots: f64,
    
    /// Maximum surface speed in knots
    #[builder(default = "0.0")]
    pub max_surface_speed_knots: f64,
    
    /// Maximum snorkel speed in knots
    #[builder(default = "0.0")]
    pub max_snorkel_speed_knots: f64,
    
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
    
    /// Maximum patrol duration in days
    #[builder(default = "0")]
    pub max_patrol_days: u32,
    
    /// Whether the submarine has air-independent propulsion
    #[builder(default = "false")]
    pub has_air_independent_propulsion: bool,
    
    /// Whether the submarine has a nuclear reactor
    #[builder(default = "false")]
    pub has_nuclear_propulsion: bool,
    
    /// Whether the submarine has a snorkel
    #[builder(default = "true")]
    pub has_snorkel: bool,
    
    /// Whether the submarine has a nuclear reactor for power generation only (not propulsion)
    #[builder(default = "false")]
    pub has_nuclear_power: bool,
    
    /// Whether the submarine has diesel-electric propulsion
    #[builder(default = "true")]
    pub has_diesel_electric: bool,
    
    /// Whether the submarine has a special operations capability
    #[builder(default = "false")]
    pub special_operations_capable: bool,
    
    /// Whether the submarine is capable of under-ice operations
    #[builder(default = "false")]
    pub under_ice_capable: bool,
    
    /// Number of special operations personnel that can be accommodated
    #[builder(default = "0")]
    pub special_operations_personnel: u32,
}

impl SubmarineBuilder {
    /// Set the vessel properties
    pub fn vessel_type(mut self, vessel_type: SubmarineType) -> Self {
        let vessel_type = VesselType::Submarine(vessel_type);
        if let Some(mut vessel) = self.vessel {
            vessel.vessel_type = vessel_type;
            self.vessel = Some(vessel);
            self
        } else {
            let vessel = Vessel::builder()
                .name("Unknown".to_string())
                .country(Country::UnitedStates)
                .vessel_type(vessel_type)
                .length_m(100.0)
                .displacement_tons(5000u32)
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
                .vessel_type(VesselType::Submarine(SubmarineType::AttackDiesel))
                .length_m(100.0)
                .displacement_tons(5000u32)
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
                .vessel_type(VesselType::Submarine(SubmarineType::AttackDiesel))
                .class(class)
                .length_m(100.0)
                .displacement_tons(5000u32)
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
                .vessel_type(VesselType::Submarine(SubmarineType::AttackDiesel))
                .length_m(100.0)
                .displacement_tons(5000u32)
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
                .vessel_type(VesselType::Submarine(SubmarineType::AttackDiesel))
                .length_m(length)
                .displacement_tons(5000u32)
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
                .vessel_type(VesselType::Submarine(SubmarineType::AttackDiesel))
                .length_m(100.0)
                .displacement_tons(displacement)
                .build()
                .unwrap();
            self.vessel = Some(vessel);
            self
        }
    }
    
    /// Set the vessel maximum depth
    pub fn max_depth_m<T: Into<Option<u32>>>(mut self, max_depth: T) -> Self {
        let max_depth = max_depth.into();
        if let Some(mut vessel) = self.vessel {
            vessel.max_depth_m = max_depth;
            self.vessel = Some(vessel);
            self
        } else {
            let vessel = Vessel::builder()
                .name("Unknown".to_string())
                .country(Country::UnitedStates)
                .vessel_type(VesselType::Submarine(SubmarineType::AttackDiesel))
                .length_m(100.0)
                .displacement_tons(5000u32)
                .max_depth_m(max_depth)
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
                surface: max_speed * 0.8, // Surface speed is typically less than submerged
                submerged: max_speed,
            };
            self.vessel = Some(vessel);
            self
        } else {
            let vessel = Vessel::builder()
                .name("Unknown".to_string())
                .country(Country::UnitedStates)
                .vessel_type(VesselType::Submarine(SubmarineType::AttackDiesel))
                .length_m(100.0)
                .displacement_tons(5000u32)
                .max_speed_knots(Speed {
                    surface: max_speed * 0.8,
                    submerged: max_speed,
                })
                .build()
                .unwrap();
            self.vessel = Some(vessel);
            self
        }
    }
    
    /// Set endurance in days
    pub fn endurance_days<T: Into<u32>>(self, days: T) -> Self {
        let days = days.into();
        self.max_endurance_days(days)
            .max_patrol_days(days)
    }
}

impl Submarine {
    /// Create a new submarine builder
    pub fn builder() -> SubmarineBuilder {
        let vessel = Vessel::builder()
            .name("Unknown".to_string())
            .country(Country::UnitedStates)
            .vessel_type(VesselType::Submarine(SubmarineType::AttackDiesel))
            .length_m(100.0)
            .displacement_tons(5000u32)
            .build()
            .unwrap();

        let mut builder = SubmarineBuilder::default();
        builder.vessel = Some(vessel);
        builder
    }
    
    /// Create a nuclear attack submarine (SSN)
    pub fn ssn(name: impl Into<String>, country: Country, class: impl Into<String>) -> Self {
        Self::builder()
            .name(name)
            .country(country)
            .vessel_type(SubmarineType::AttackNuclear)
            .class(class)
            .has_nuclear_propulsion(true)
            .has_diesel_electric(false)
            .max_depth_m(Some(500))
            .max_speed_knots(35.0)
            .torpedo_tubes(4u32)
            .max_torpedoes(38u32)
            .build()
            .unwrap()
    }
    
    /// Create a diesel-electric attack submarine (SSK)
    pub fn ssk(name: impl Into<String>, country: Country, class: impl Into<String>) -> Self {
        Self::builder()
            .name(name)
            .country(country)
            .vessel_type(SubmarineType::AttackDiesel)
            .class(class)
            .has_nuclear_propulsion(false)
            .has_diesel_electric(true)
            .max_depth_m(Some(300))
            .max_speed_knots(20.0)
            .torpedo_tubes(6u32)
            .max_torpedoes(18u32)
            .build()
            .unwrap()
    }
    
    /// Create a ballistic missile submarine (SSBN)
    pub fn ssbn(name: impl Into<String>, country: Country, class: impl Into<String>) -> Self {
        Self::builder()
            .name(name)
            .country(country)
            .vessel_type(SubmarineType::BallisticMissile)
            .class(class)
            .has_nuclear_propulsion(true)
            .has_diesel_electric(false)
            .max_depth_m(Some(500))
            .max_speed_knots(25.0)
            .torpedo_tubes(4u32)
            .max_torpedoes(20u32)
            .missile_tubes(16u32)
            .max_missiles(16u32)
            .build()
            .unwrap()
    }
    
    /// Get the submarine type as a string
    pub fn type_name(&self) -> &str {
        match self.vessel.vessel_type {
            VesselType::Submarine(ref submarine_type) => match submarine_type {
                SubmarineType::BallisticMissile => "SSBN",
                SubmarineType::GuidedMissile => "SSGN",
                SubmarineType::AttackNuclear => "SSN",
                SubmarineType::AttackDiesel => "SSK",
                SubmarineType::Special => "SSA",
                SubmarineType::Research => "SSR",
                SubmarineType::Custom(ref name) => name,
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
    
    /// Get the maximum submerged speed in knots
    pub fn max_submerged_speed(&self) -> f64 {
        self.max_sprint_speed_knots.max(self.vessel.max_speed_knots.submerged)
    }
    
    /// Get the maximum surface speed in knots
    pub fn max_surface_speed(&self) -> f64 {
        self.max_surface_speed_knots.max(self.vessel.max_speed_knots.surface)
    }
    
    /// Get the maximum depth in meters
    pub fn max_depth(&self) -> Option<u32> {
        match (self.max_diving_depth_m, self.max_operating_depth_m, self.vessel.max_depth_m) {
            (Some(depth), _, _) => Some(depth),
            (None, Some(depth), _) => Some(depth),
            (None, None, depth) => depth,
        }
    }
    
    /// Get the crush depth in meters
    pub fn crush_depth(&self) -> Option<u32> {
        self.crush_depth_m.or_else(|| {
            self.max_depth().map(|depth| (depth as f64 * 1.5) as u32)
        })
    }
    
    /// Get the crew complement
    pub fn crew_complement(&self) -> CrewComplement {
        let officer_count = if self.officer_count > 0 {
            self.officer_count
        } else {
            // Approximate officers as 20% of total crew
            (self.crew_count as f64 * 0.2) as u32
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
            special: self.special_operations_personnel,
        }
    }
    
    /// Calculate maximum endurance in days
    pub fn calculate_max_endurance(&self) -> u32 {
        if self.has_nuclear_propulsion {
            // Nuclear submarines are typically limited by food, not fuel
            self.max_patrol_days.max(90) // Default to 90 days if not specified
        } else if self.has_air_independent_propulsion {
            // AIP subs typically have 2-3 weeks submerged endurance
            self.max_endurance_days.max(21)
        } else {
            // Diesel-electric typically 1-2 weeks submerged
            self.max_endurance_days.max(14)
        }
    }
    
    /// Calculate the maximum submerged endurance in days
    pub fn max_submerged_endurance(&self) -> u32 {
        if self.has_nuclear_propulsion {
            // Limited by food supplies, not power
            self.max_patrol_days.max(90)
        } else if self.has_air_independent_propulsion {
            // AIP typically adds 2-3 weeks submerged endurance
            21
        } else {
            // Diesel-electric typically limited to a few days submerged
            3
        }
    }
    
    /// Calculate the indiscretion ratio (time snorkeling vs. total time)
    pub fn indiscretion_ratio(&self) -> Option<f64> {
        if self.has_nuclear_propulsion {
            // Nuclear submarines don't need to snorkel
            Some(0.0)
        } else if self.has_air_independent_propulsion {
            // AIP systems reduce snorkeling requirements significantly
            Some(0.05) // 5% of time spent snorkeling
        } else if self.has_diesel_electric && self.has_snorkel {
            // Conventional diesel-electric submarines 
            Some(0.2) // 20% of time spent snorkeling
        } else if self.has_diesel_electric {
            // Very old diesel subs without snorkel
            Some(0.5) // 50% of time on surface
        } else {
            None // Unknown propulsion system
        }
    }
    
    /// Calculate the acoustic signature level (lower is quieter)
    pub fn acoustic_signature(&self) -> f64 {
        let base_level = match self.vessel.vessel_type {
            VesselType::Submarine(SubmarineType::AttackNuclear) => 0.3, // SSNs are generally quiet
            VesselType::Submarine(SubmarineType::BallisticMissile) => 0.25, // SSBNs are very quiet
            VesselType::Submarine(SubmarineType::GuidedMissile) => 0.3,
            VesselType::Submarine(SubmarineType::AttackDiesel) => {
                if self.has_air_independent_propulsion {
                    0.2 // AIP is very quiet
                } else {
                    0.4 // Diesel-electric when not snorkeling
                }
            }
            _ => 0.5,
        };
        
        // Adjust based on submarine generation/age
        if let Some(commission_date) = self.vessel.commission_date {
            let current_year = chrono::Local::now().year();
            let age = current_year - commission_date.year();
            
            // Newer submarines are generally quieter
            if age < 10 {
                base_level * 0.8 // Very modern
            } else if age < 20 {
                base_level * 0.9 // Modern
            } else if age < 40 {
                base_level * 1.0 // Standard
            } else {
                base_level * 1.3 // Older design, louder
            }
        } else {
            base_level
        }
    }
    
    /// Get the propulsion type based on the submarine configuration
    pub fn determine_propulsion_type(&self) -> PropulsionType {
        if self.has_nuclear_propulsion {
            PropulsionType::Nuclear
        } else if self.has_air_independent_propulsion && self.has_diesel_electric {
            PropulsionType::Hybrid(vec![
                PropulsionType::AirIndependent,
                PropulsionType::DieselElectric
            ])
        } else if self.has_air_independent_propulsion {
            PropulsionType::AirIndependent
        } else if self.has_diesel_electric {
            PropulsionType::DieselElectric
        } else {
            PropulsionType::BatteryElectric
        }
    }
    
    /// Get the submarine designation (e.g., SSN-688)
    pub fn military_designation(&self) -> String {
        if let Some(ref designation) = self.vessel.designation {
            return designation.clone();
        }
        
        match self.vessel.vessel_type {
            VesselType::Submarine(ref sub_type) => {
                let prefix = match sub_type {
                    SubmarineType::BallisticMissile => "SSBN",
                    SubmarineType::GuidedMissile => "SSGN",
                    SubmarineType::AttackNuclear => "SSN",
                    SubmarineType::AttackDiesel => "SS",
                    SubmarineType::Special => "SSA",
                    SubmarineType::Research => "SSR",
                    SubmarineType::Custom(_) => "SS",
                };
                
                match self.vessel.country {
                    Country::UnitedStates => format!("{}-???", prefix),
                    Country::Russia => format!("{}", self.vessel.name),
                    Country::UnitedKingdom => {
                        if let Some(ref class) = self.vessel.class {
                            format!("HMS {} ({})", self.vessel.name, class)
                        } else {
                            format!("HMS {}", self.vessel.name)
                        }
                    },
                    _ => self.vessel.name.clone(),
                }
            },
            _ => self.vessel.name.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;
    
    #[test]
    fn test_submarine_builder() {
        let sub = Submarine::builder()
            .name("Virginia")
            .vessel_type(SubmarineType::AttackNuclear)
            .country(Country::UnitedStates)
            .class("Virginia")
            .build()
            .unwrap();
        
        assert_eq!(sub.vessel.name, "Virginia");
        assert_eq!(sub.vessel.country, Country::UnitedStates);
        
        if let VesselType::Submarine(sub_type) = sub.vessel.vessel_type {
            assert_eq!(sub_type, SubmarineType::AttackNuclear);
        } else {
            panic!("Wrong vessel type");
        }
    }
    
    #[test]
    fn test_submarine_factory_methods() {
        let ssn = Submarine::ssn("Virginia", Country::UnitedStates, "Virginia");
        let ssk = Submarine::ssk("Kilo", Country::Russia, "Kilo");
        let ssbn = Submarine::ssbn("Ohio", Country::UnitedStates, "Ohio");
        
        // Test SSN
        assert!(ssn.has_nuclear_propulsion);
        assert!(!ssn.has_diesel_electric);
        assert_eq!(ssn.type_name(), "SSN");
        
        // Test SSK
        assert!(!ssk.has_nuclear_propulsion);
        assert!(ssk.has_diesel_electric);
        assert_eq!(ssk.type_name(), "SSK");
        
        // Test SSBN
        assert!(ssbn.has_nuclear_propulsion);
        assert!(ssbn.missile_tubes > 0);
        assert_eq!(ssbn.type_name(), "SSBN");
    }
    
    #[test]
    fn test_submarine_properties() {
        let mut sub = Submarine::ssn("Virginia", Country::UnitedStates, "Virginia");
        
        // Test acoustic signature calculation
        let base_signature = sub.acoustic_signature();
        sub.vessel.commission_date = Some(NaiveDate::from_ymd_opt(2000, 1, 1).unwrap());
        let newer_signature = sub.acoustic_signature();
        assert!(newer_signature <= base_signature);
        
        // Test endurance calculations
        assert!(sub.max_submerged_endurance() > 30); // Nuclear sub should have long endurance
        assert_eq!(sub.indiscretion_ratio(), Some(0.0)); // Nuclear sub doesn't need to snorkel
        
        // Test diesel sub
        let mut diesel_sub = Submarine::ssk("Kilo", Country::Russia, "Kilo");
        assert!(diesel_sub.max_submerged_endurance() < sub.max_submerged_endurance());
        assert!(diesel_sub.indiscretion_ratio().unwrap() > 0.0);
        
        // Test AIP
        diesel_sub.has_air_independent_propulsion = true;
        assert!(diesel_sub.max_submerged_endurance() > 3); // AIP extends submerged endurance
        assert!(diesel_sub.indiscretion_ratio().unwrap() < 0.2); // AIP reduces need to snorkel
    }
} 