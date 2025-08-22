//! Base Vessel implementation that serves as the foundation for all underwater vehicles.

use std::collections::HashSet;
use uuid::Uuid;
use chrono::NaiveDate;
use serde::{Serialize, Deserialize};
use derive_builder::Builder;

use crate::data::countries::Country;
use crate::systems::{
    propulsion::PropulsionSystem,
    power::PowerPlant,
    hull::Hull,
    sensors::SensorSuite,
    weapons::WeaponSystem,
    communications::CommunicationSystem,
    life_support::LifeSupportSystem,
    automation::AutomationLevel,
};
use crate::physics::{Position3D, Orientation, Velocity3D};
use super::{VesselType, OperationalStatus};

/// Type for representing speed in different conditions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Speed {
    /// Maximum speed when surfaced (in knots)
    pub surface: f64,
    /// Maximum speed when submerged (in knots)
    pub submerged: f64,
}

impl Default for Speed {
    fn default() -> Self {
        Self {
            surface: 0.0,
            submerged: 0.0,
        }
    }
}

/// Type for representing vessel endurance capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Endurance {
    /// Maximum range at economic speed (in nautical miles)
    pub range_nm: Option<u32>,
    /// Maximum time at sea (in days)
    pub days: Option<u32>,
    /// Maximum submerged time before requiring surface/snorkel (in hours)
    pub submerged_hours: Option<u32>,
}

impl Default for Endurance {
    fn default() -> Self {
        Self {
            range_nm: None,
            days: None,
            submerged_hours: None,
        }
    }
}

/// Crew complement information
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrewComplement {
    /// Number of officers
    pub officers: u32,
    /// Number of enlisted personnel
    pub enlisted: u32,
    /// Special personnel (scientists, SEALs, etc.)
    pub special: u32,
}

impl Default for CrewComplement {
    fn default() -> Self {
        Self {
            officers: 0,
            enlisted: 0,
            special: 0,
        }
    }
}

/// Stealth characteristics profile
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StealthProfile {
    /// Acoustic signature (lower is stealthier)
    pub acoustic: f64, 
    /// Thermal signature (lower is stealthier)
    pub thermal: f64,
    /// Magnetic signature (lower is stealthier)
    pub magnetic: f64,
    /// Wake signature (lower is stealthier)
    pub wake: f64,
}

impl Default for StealthProfile {
    fn default() -> Self {
        Self {
            acoustic: 0.5,
            thermal: 0.5,
            magnetic: 0.5,
            wake: 0.5,
        }
    }
}

/// Maintenance requirements and schedule
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MaintenanceSchedule {
    /// Days between routine maintenance
    pub routine_days: u32,
    /// Days between major overhauls
    pub overhaul_days: u32,
    /// Current maintenance status as percentage (100% = perfect condition)
    pub condition: f64,
    /// Date of last maintenance
    pub last_maintenance: Option<NaiveDate>,
}

impl Default for MaintenanceSchedule {
    fn default() -> Self {
        Self {
            routine_days: 30,
            overhaul_days: 365,
            condition: 100.0,
            last_maintenance: None,
        }
    }
}

/// Base vessel struct that represents any underwater vehicle
#[derive(Debug, Clone, Builder, Serialize, Deserialize)]
#[builder(pattern = "owned", setter(into))]
pub struct Vessel {
    /// Unique identifier
    #[builder(default = "Uuid::new_v4()")]
    pub id: Uuid,
    
    /// Vessel name
    pub name: String,
    
    /// Military designation (e.g., SSN-774)
    #[builder(default)]
    pub designation: Option<String>,
    
    /// Vessel class (e.g., "Virginia", "Kilo")
    #[builder(default)]
    pub class: Option<String>,
    
    /// Country of origin/operation
    pub country: Country,
    
    /// Type of vessel
    pub vessel_type: VesselType,
    
    // Physical characteristics
    
    /// Length in meters
    pub length_m: f64,
    
    /// Beam (width) in meters
    #[builder(default = "0.0")]
    pub beam_m: f64,
    
    /// Displacement in tons
    pub displacement_tons: u32,
    
    // Performance characteristics
    
    /// Maximum operational depth in meters
    #[builder(default)]
    pub max_depth_m: Option<u32>,
    
    /// Crush depth in meters
    #[builder(default)]
    pub crush_depth_m: Option<u32>,
    
    /// Maximum speed (surface and submerged) in knots
    #[builder(default)]
    pub max_speed_knots: Speed,
    
    /// Endurance capabilities
    #[builder(default)]
    pub endurance: Endurance,
    
    // Systems
    
    /// Propulsion system
    #[builder(default)]
    pub propulsion: PropulsionSystem,
    
    /// Power generation system
    #[builder(default)]
    pub power_plant: PowerPlant,
    
    /// Hull characteristics
    #[builder(default)]
    pub hull: Hull,
    
    /// Sensor suite
    #[builder(default)]
    pub sensors: SensorSuite,
    
    /// Weapon systems
    #[builder(default)]
    pub weapons: WeaponSystem,
    
    /// Communication systems
    #[builder(default)]
    pub communications: CommunicationSystem,
    
    /// Life support systems (if applicable)
    #[builder(default)]
    pub life_support: Option<LifeSupportSystem>,
    
    // Operational
    
    /// Crew information (if applicable)
    #[builder(default)]
    pub crew: Option<CrewComplement>,
    
    /// Stealth characteristics
    #[builder(default)]
    pub stealth: StealthProfile,
    
    /// Level of automation
    #[builder(default)]
    pub automation: AutomationLevel,
    
    /// Maintenance requirements
    #[builder(default)]
    pub maintenance: MaintenanceSchedule,
    
    /// Current operational status
    #[builder(default = "OperationalStatus::Active")]
    pub operational_status: OperationalStatus,
    
    // Simulation state
    
    /// Current position
    #[builder(default)]
    pub position: Position3D,
    
    /// Current orientation
    #[builder(default)]
    pub orientation: Orientation,
    
    /// Current velocity
    #[builder(default)]
    pub velocity: Velocity3D,
    
    /// Current rate of depth change in m/s
    #[builder(default = "0.0")]
    pub depth_rate: f64,
    
    // Metadata
    
    /// Date vessel was commissioned
    #[builder(default)]
    pub commission_date: Option<NaiveDate>,
    
    /// Date vessel was decommissioned (if applicable)
    #[builder(default)]
    pub decommission_date: Option<NaiveDate>,
    
    /// Tags for filtering and categorization
    #[builder(default)]
    pub tags: HashSet<String>,
    
    /// Additional notes
    #[builder(default)]
    pub notes: Option<String>,
}

impl Vessel {
    /// Creates a new builder for constructing a Vessel
    pub fn builder() -> VesselBuilder {
        VesselBuilder::default()
    }
    
    /// Returns the full name of the vessel, including class if available
    pub fn full_name(&self) -> String {
        if let Some(class) = &self.class {
            format!("{} class {}", class, self.name)
        } else {
            self.name.clone()
        }
    }
    
    /// Returns true if the vessel is currently operational
    pub fn is_operational(&self) -> bool {
        matches!(self.operational_status, OperationalStatus::Active | OperationalStatus::Training)
    }
    
    /// Returns the current depth below sea level in meters
    pub fn current_depth(&self) -> f64 {
        -self.position.z
    }
    
    /// Returns true if the vessel is currently at periscope depth
    pub fn at_periscope_depth(&self) -> bool {
        let depth = self.current_depth();
        depth > 5.0 && depth < 25.0
    }
    
    /// Returns true if the vessel is surfaced
    pub fn is_surfaced(&self) -> bool {
        self.current_depth() < 1.0
    }
    
    /// Returns the current speed in knots
    pub fn current_speed(&self) -> f64 {
        // Convert m/s to knots
        self.velocity.magnitude() * 1.94384
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vessel::SubmarineType;
    
    #[test]
    fn test_vessel_builder() {
        let vessel = Vessel::builder()
            .name("USS Virginia")
            .designation(Some("SSN-774".to_string()))
            .class(Some("Virginia".to_string()))
            .country(Country::UnitedStates)
            .vessel_type(VesselType::Submarine(SubmarineType::AttackNuclear))
            .length_m(115.0)
            .displacement_tons(7800u32)
            .build()
            .unwrap();
            
        assert_eq!(vessel.name, "USS Virginia");
        assert_eq!(vessel.designation, Some("SSN-774".to_string()));
        assert_eq!(vessel.class, Some("Virginia".to_string()));
        assert_eq!(vessel.country, Country::UnitedStates);
        assert_eq!(vessel.vessel_type, VesselType::Submarine(SubmarineType::AttackNuclear));
    }
    
    #[test]
    fn test_vessel_methods() {
        let mut vessel = Vessel::builder()
            .name("USS Virginia")
            .country(Country::UnitedStates)
            .vessel_type(VesselType::Submarine(SubmarineType::AttackNuclear))
            .length_m(115.0)
            .displacement_tons(7800u32)
            .build()
            .unwrap();
        
        assert_eq!(vessel.full_name(), "USS Virginia");
        
        vessel.class = Some("Virginia".to_string());
        assert_eq!(vessel.full_name(), "Virginia class USS Virginia");
        
        assert!(vessel.is_operational());
        vessel.operational_status = OperationalStatus::Maintenance;
        assert!(!vessel.is_operational());
        
        assert!(vessel.is_surfaced());
        vessel.position.z = -20.0;
        assert!(!vessel.is_surfaced());
        assert!(vessel.at_periscope_depth());
        vessel.position.z = -100.0;
        assert!(!vessel.at_periscope_depth());
    }
} 