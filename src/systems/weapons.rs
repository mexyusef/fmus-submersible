//! Weapon systems for underwater vessels.
//!
//! This module defines the various weapon systems used by underwater vessels,
//! including torpedo tubes, missile systems, mines, and countermeasures.

use serde::{Serialize, Deserialize};
use strum_macros::{Display, EnumString};

/// Complete weapon system for a vessel
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeaponSystem {
    /// Torpedo tubes and torpedoes
    pub torpedo_tubes: Vec<TorpedoTube>,
    
    /// Missile systems (if equipped)
    pub missile_systems: Option<Vec<MissileSystem>>,
    
    /// Mine systems (if equipped)
    pub mines: Option<Vec<Mine>>,
    
    /// Countermeasure systems
    pub countermeasures: Vec<Countermeasure>,
    
    /// Special weapons (if equipped)
    pub special_weapons: Vec<SpecialWeapon>,
}

/// Torpedo tube system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TorpedoTube {
    /// Tube identifier
    pub tube_id: u32,
    
    /// Tube size/diameter
    pub tube_size: TorpedoSize,
    
    /// Location on vessel
    pub location: TubeLocation,
    
    /// Reload time in seconds
    pub reload_time_seconds: u32,
    
    /// Currently loaded torpedo (if any)
    pub loaded_torpedo: Option<Torpedo>,
    
    /// Available torpedoes for loading
    pub available_torpedoes: Vec<Torpedo>,
    
    /// Current status
    pub status: WeaponStatus,
}

/// Torpedo size classifications
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum TorpedoSize {
    /// Heavy weight torpedo (21-inch/533mm)
    HeavyWeight,
    
    /// Medium weight torpedo (400mm)
    MediumWeight,
    
    /// Light weight torpedo (324mm)
    LightWeight,
    
    /// Custom size in millimeters
    Custom(u32),
}

/// Torpedo tube locations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum TubeLocation {
    /// Forward torpedo room
    Forward,
    
    /// Aft torpedo room
    Aft,
    
    /// Amidships
    Amidships,
    
    /// External mount
    External,
}

/// Torpedo weapon
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Torpedo {
    /// Torpedo designation/model
    pub model: String,
    
    /// Torpedo type
    pub torpedo_type: TorpedoType,
    
    /// Diameter in millimeters
    pub diameter_mm: u32,
    
    /// Length in meters
    pub length_m: f64,
    
    /// Weight in kilograms
    pub weight_kg: f64,
    
    /// Maximum range in meters
    pub max_range_m: f64,
    
    /// Maximum speed in knots
    pub max_speed_knots: f64,
    
    /// Warhead type and weight
    pub warhead: Warhead,
    
    /// Guidance system
    pub guidance: GuidanceSystem,
    
    /// Propulsion system
    pub propulsion: TorpedoPropulsion,
}

/// Types of torpedoes
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum TorpedoType {
    /// Anti-submarine torpedo
    AntiSubmarine,
    
    /// Anti-surface torpedo
    AntiSurface,
    
    /// Dual-purpose torpedo
    DualPurpose,
    
    /// Practice/training torpedo
    Practice,
    
    /// Custom torpedo type
    Custom(String),
}

/// Warhead specifications
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Warhead {
    /// Warhead type
    pub warhead_type: WarheadType,
    
    /// Weight in kilograms
    pub weight_kg: f64,
    
    /// Explosive yield (if applicable)
    pub yield_kg_tnt: Option<f64>,
}

/// Types of warheads
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum WarheadType {
    /// High explosive
    HighExplosive,
    
    /// Shaped charge
    ShapedCharge,
    
    /// Nuclear warhead
    Nuclear,
    
    /// Practice warhead (inert)
    Practice,
    
    /// Custom warhead type
    Custom(String),
}

/// Guidance systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum GuidanceSystem {
    /// Wire-guided
    WireGuided,
    
    /// Active acoustic homing
    ActiveAcoustic,
    
    /// Passive acoustic homing
    PassiveAcoustic,
    
    /// Wake homing
    WakeHoming,
    
    /// Inertial guidance
    Inertial,
    
    /// GPS guidance
    GPS,
    
    /// Combined guidance system
    Combined(Vec<GuidanceSystem>),
}

/// Torpedo propulsion systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum TorpedoPropulsion {
    /// Electric motor with battery
    Electric,
    
    /// Otto fuel engine
    OttoFuel,
    
    /// Closed-cycle engine
    ClosedCycle,
    
    /// Rocket propulsion
    Rocket,
    
    /// Custom propulsion
    Custom(String),
}

/// Missile system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MissileSystem {
    /// System name/designation
    pub name: String,
    
    /// Type of missile system
    pub system_type: MissileSystemType,
    
    /// Number of launch cells/tubes
    pub launch_cells: u32,
    
    /// Available missiles
    pub missiles: Vec<Missile>,
    
    /// Current status
    pub status: WeaponStatus,
}

/// Types of missile systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum MissileSystemType {
    /// Vertical Launch System
    VerticalLaunch,
    
    /// Horizontal launch tubes
    HorizontalLaunch,
    
    /// Ballistic missile system
    BallisticMissile,
    
    /// Cruise missile system
    CruiseMissile,
    
    /// Custom missile system
    Custom(String),
}

/// Missile weapon
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Missile {
    /// Missile designation/model
    pub model: String,
    
    /// Missile type
    pub missile_type: MissileType,
    
    /// Length in meters
    pub length_m: f64,
    
    /// Diameter in meters
    pub diameter_m: f64,
    
    /// Weight in kilograms
    pub weight_kg: f64,
    
    /// Maximum range in kilometers
    pub max_range_km: f64,
    
    /// Maximum speed (Mach number)
    pub max_speed_mach: f64,
    
    /// Warhead
    pub warhead: Warhead,
    
    /// Guidance system
    pub guidance: GuidanceSystem,
}

/// Types of missiles
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum MissileType {
    /// Ballistic missile
    Ballistic,
    
    /// Cruise missile
    Cruise,
    
    /// Anti-ship missile
    AntiShip,
    
    /// Land attack missile
    LandAttack,
    
    /// Anti-aircraft missile
    AntiAircraft,
    
    /// Custom missile type
    Custom(String),
}

/// Mine weapon
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mine {
    /// Mine designation/model
    pub model: String,
    
    /// Mine type
    pub mine_type: MineType,
    
    /// Weight in kilograms
    pub weight_kg: f64,
    
    /// Warhead
    pub warhead: Warhead,
    
    /// Activation mechanism
    pub activation: MineActivation,
    
    /// Deployment depth range
    pub depth_range_m: (f64, f64),
}

/// Types of mines
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum MineType {
    /// Bottom mine
    Bottom,
    
    /// Moored mine
    Moored,
    
    /// Drifting mine
    Drifting,
    
    /// Influence mine
    Influence,
    
    /// Custom mine type
    Custom(String),
}

/// Mine activation mechanisms
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum MineActivation {
    /// Contact activation
    Contact,
    
    /// Magnetic influence
    Magnetic,
    
    /// Acoustic influence
    Acoustic,
    
    /// Pressure influence
    Pressure,
    
    /// Combined influence
    Combined(Vec<MineActivation>),
}

/// Countermeasure systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Countermeasure {
    /// Countermeasure name
    pub name: String,
    
    /// Type of countermeasure
    pub countermeasure_type: CountermeasureType,
    
    /// Number available
    pub quantity: u32,
    
    /// Effectiveness rating (0.0 to 1.0)
    pub effectiveness: f64,
    
    /// Current status
    pub status: WeaponStatus,
}

/// Types of countermeasures
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum CountermeasureType {
    /// Acoustic decoy
    AcousticDecoy,
    
    /// Bubble wake decoy
    BubbleWake,
    
    /// Chaff dispenser
    Chaff,
    
    /// Flare dispenser
    Flare,
    
    /// Electronic jammer
    ElectronicJammer,
    
    /// Custom countermeasure
    Custom(String),
}

/// Special weapons
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpecialWeapon {
    /// Weapon name
    pub name: String,
    
    /// Weapon type
    pub weapon_type: SpecialWeaponType,
    
    /// Quantity available
    pub quantity: u32,
    
    /// Current status
    pub status: WeaponStatus,
}

/// Types of special weapons
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum SpecialWeaponType {
    /// Depth charge
    DepthCharge,
    
    /// Limpet mine
    LimpetMine,
    
    /// Swimmer delivery vehicle
    SwimmerDeliveryVehicle,
    
    /// Unmanned underwater vehicle
    UUV,
    
    /// Custom special weapon
    Custom(String),
}

/// Weapon system status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Display, EnumString)]
pub enum WeaponStatus {
    /// System is ready to fire
    Ready,
    
    /// System is loading
    Loading,
    
    /// System is reloading
    Reloading,
    
    /// System is offline for maintenance
    Maintenance,
    
    /// System has failed
    Failed,
    
    /// System is in safe mode
    Safe,
}

impl WeaponSystem {
    /// Create a basic weapon system
    pub fn basic() -> Self {
        Self {
            torpedo_tubes: vec![
                TorpedoTube::forward_tube(1, TorpedoSize::HeavyWeight),
                TorpedoTube::forward_tube(2, TorpedoSize::HeavyWeight),
                TorpedoTube::forward_tube(3, TorpedoSize::HeavyWeight),
                TorpedoTube::forward_tube(4, TorpedoSize::HeavyWeight),
            ],
            missile_systems: None,
            mines: None,
            countermeasures: vec![
                Countermeasure::acoustic_decoy("ADC Mk 3", 20),
                Countermeasure::bubble_wake("Bubble Wake Mk 1", 10),
            ],
            special_weapons: Vec::new(),
        }
    }
    
    /// Get ready torpedo tubes
    pub fn ready_torpedo_tubes(&self) -> Vec<&TorpedoTube> {
        self.torpedo_tubes.iter()
            .filter(|tube| tube.status == WeaponStatus::Ready)
            .collect()
    }
    
    /// Get total torpedo count
    pub fn total_torpedo_count(&self) -> u32 {
        self.torpedo_tubes.iter()
            .map(|tube| {
                let loaded = if tube.loaded_torpedo.is_some() { 1 } else { 0 };
                loaded + tube.available_torpedoes.len() as u32
            })
            .sum()
    }
}

impl TorpedoTube {
    /// Create a forward torpedo tube
    pub fn forward_tube(tube_id: u32, tube_size: TorpedoSize) -> Self {
        Self {
            tube_id,
            tube_size,
            location: TubeLocation::Forward,
            reload_time_seconds: 300, // 5 minutes
            loaded_torpedo: Some(Torpedo::mk48_adcap()),
            available_torpedoes: vec![
                Torpedo::mk48_adcap(),
                Torpedo::mk48_adcap(),
            ],
            status: WeaponStatus::Ready,
        }
    }
    
    /// Check if tube is ready to fire
    pub fn is_ready_to_fire(&self) -> bool {
        self.status == WeaponStatus::Ready && self.loaded_torpedo.is_some()
    }
    
    /// Fire the loaded torpedo
    pub fn fire(&mut self) -> Option<Torpedo> {
        if self.is_ready_to_fire() {
            let torpedo = self.loaded_torpedo.take();
            self.status = WeaponStatus::Reloading;
            torpedo
        } else {
            None
        }
    }
}

impl Torpedo {
    /// Create a Mk 48 ADCAP torpedo
    pub fn mk48_adcap() -> Self {
        Self {
            model: "Mk 48 ADCAP".to_string(),
            torpedo_type: TorpedoType::DualPurpose,
            diameter_mm: 533,
            length_m: 5.8,
            weight_kg: 1676.0,
            max_range_m: 50000.0,
            max_speed_knots: 55.0,
            warhead: Warhead {
                warhead_type: WarheadType::HighExplosive,
                weight_kg: 295.0,
                yield_kg_tnt: Some(295.0),
            },
            guidance: GuidanceSystem::Combined(vec![
                GuidanceSystem::WireGuided,
                GuidanceSystem::ActiveAcoustic,
                GuidanceSystem::PassiveAcoustic,
            ]),
            propulsion: TorpedoPropulsion::OttoFuel,
        }
    }
}

impl Countermeasure {
    /// Create an acoustic decoy countermeasure
    pub fn acoustic_decoy(name: &str, quantity: u32) -> Self {
        Self {
            name: name.to_string(),
            countermeasure_type: CountermeasureType::AcousticDecoy,
            quantity,
            effectiveness: 0.7,
            status: WeaponStatus::Ready,
        }
    }
    
    /// Create a bubble wake countermeasure
    pub fn bubble_wake(name: &str, quantity: u32) -> Self {
        Self {
            name: name.to_string(),
            countermeasure_type: CountermeasureType::BubbleWake,
            quantity,
            effectiveness: 0.6,
            status: WeaponStatus::Ready,
        }
    }
}

impl Default for WeaponSystem {
    fn default() -> Self {
        Self::basic()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_weapon_system_creation() {
        let weapons = WeaponSystem::basic();
        assert_eq!(weapons.torpedo_tubes.len(), 4);
        assert!(!weapons.countermeasures.is_empty());
    }
    
    #[test]
    fn test_torpedo_tube_firing() {
        let mut tube = TorpedoTube::forward_tube(1, TorpedoSize::HeavyWeight);
        assert!(tube.is_ready_to_fire());
        
        let torpedo = tube.fire();
        assert!(torpedo.is_some());
        assert!(!tube.is_ready_to_fire());
        assert_eq!(tube.status, WeaponStatus::Reloading);
    }
    
    #[test]
    fn test_torpedo_creation() {
        let torpedo = Torpedo::mk48_adcap();
        assert_eq!(torpedo.model, "Mk 48 ADCAP");
        assert_eq!(torpedo.diameter_mm, 533);
        assert_eq!(torpedo.torpedo_type, TorpedoType::DualPurpose);
    }
}
