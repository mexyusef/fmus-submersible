//! Vessel module for underwater military vehicles.
//!
//! This module contains the vessel type definitions and implementations for
//! various underwater military vehicles, including submarines and surface ships.

mod vessel;
pub mod submarine;
pub mod ship;
pub mod uuv;
pub mod auv;
pub mod dsrv;

pub use vessel::*;
pub use submarine::Submarine;
pub use ship::Ship;
pub use uuv::UUV;
pub use auv::AUV;
pub use dsrv::DSRV;

/// Vessel types supported by the library.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum VesselType {
    /// Submarine (underwater vessel)
    Submarine(SubmarineType),
    
    /// Surface ship
    Ship(ShipType),
    
    /// Unmanned underwater vehicle
    UUV(UUVType),

    /// Autonomous underwater vehicle
    AUV(AUVType),

    /// Deep submergence rescue vehicle
    DSRV(DSRVType),

    /// Unmanned surface vehicle
    USV,

    /// Other vessel type (with custom name)
    Other(String),
}

/// Submarine types
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum SubmarineType {
    /// Ballistic missile submarine (SSBN)
    BallisticMissile,
    
    /// Guided missile submarine (SSGN)
    GuidedMissile,
    
    /// Nuclear-powered attack submarine (SSN)
    AttackNuclear,
    
    /// Diesel-electric attack submarine (SSK)
    AttackDiesel,
    
    /// Special purpose submarine
    Special,
    
    /// Research submarine
    Research,
    
    /// Custom submarine type
    Custom(String),
}

/// Ship types
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum ShipType {
    /// Aircraft carrier (non-nuclear)
    AircraftCarrier,
    
    /// Nuclear-powered aircraft carrier
    AircraftCarrierNuclear,
    
    /// Destroyer
    Destroyer,
    
    /// Frigate
    Frigate,
    
    /// Cruiser
    Cruiser,
    
    /// Corvette
    Corvette,
    
    /// Patrol boat
    PatrolBoat,
    
    /// Landing platform dock
    LandingPlatformDock,
    
    /// Landing helicopter dock
    LandingHelicopterDock,
    
    /// Submarine (for unusual classifications)
    Submarine,
    
    /// Research vessel
    Research,
    
    /// Amphibious assault ship
    AmphibiousAssault,
    
    /// Custom ship type
    Custom(String),
}

/// Types of Unmanned Underwater Vehicles (UUV)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum UUVType {
    /// Combat UUV
    Combat,

    /// Mine warfare UUV
    MineWarfare,

    /// Intelligence gathering UUV
    Intelligence,

    /// Surveillance UUV
    Surveillance,

    /// Torpedo UUV
    Torpedo,

    /// Custom UUV type
    Custom(String),
}

/// Types of Autonomous Underwater Vehicles (AUV)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum AUVType {
    /// Scientific research AUV
    Research,

    /// Ocean mapping AUV
    Mapping,

    /// Environmental monitoring AUV
    Environmental,

    /// Deep sea exploration AUV
    DeepSea,

    /// Commercial survey AUV
    Survey,

    /// Custom AUV type
    Custom(String),
}

/// Types of Deep Submergence Rescue Vehicles (DSRV)
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum DSRVType {
    /// Submarine rescue vehicle
    SubmarineRescue,

    /// Deep sea rescue vehicle
    DeepSeaRescue,

    /// Emergency response vehicle
    EmergencyResponse,

    /// Custom DSRV type
    Custom(String),
}

/// Operational status of a vessel
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum OperationalStatus {
    /// In active service
    Active,
    
    /// In reserve status
    Reserve,
    
    /// Under construction
    UnderConstruction,
    
    /// In testing and sea trials
    SeaTrials,
    
    /// In refit/overhaul
    Refit,
    
    /// In maintenance
    Maintenance,

    /// Conducting training operations
    Training,

    /// Decommissioned
    Decommissioned,
    
    /// Struck from naval register
    Struck,
    
    /// Scrapped
    Scrapped,
    
    /// Sunk
    Sunk,
    
    /// Lost
    Lost,
    
    /// Captured by another country
    Captured,
    
    /// Sold to another country
    Sold,
}

impl std::fmt::Display for VesselType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VesselType::Submarine(sub_type) => match sub_type {
                SubmarineType::BallisticMissile => write!(f, "Ballistic Missile Submarine (SSBN)"),
                SubmarineType::GuidedMissile => write!(f, "Guided Missile Submarine (SSGN)"),
                SubmarineType::AttackNuclear => write!(f, "Nuclear Attack Submarine (SSN)"),
                SubmarineType::AttackDiesel => write!(f, "Diesel-Electric Attack Submarine (SSK)"),
                SubmarineType::Special => write!(f, "Special Purpose Submarine"),
                SubmarineType::Research => write!(f, "Research Submarine"),
                SubmarineType::Custom(name) => write!(f, "Custom Submarine: {}", name),
            },
            VesselType::Ship(ship_type) => match ship_type {
                ShipType::AircraftCarrier => write!(f, "Aircraft Carrier (CV)"),
                ShipType::AircraftCarrierNuclear => write!(f, "Nuclear Aircraft Carrier (CVN)"),
                ShipType::Destroyer => write!(f, "Destroyer (DDG)"),
                ShipType::Frigate => write!(f, "Frigate (FFG)"),
                ShipType::Cruiser => write!(f, "Cruiser (CG)"),
                ShipType::Corvette => write!(f, "Corvette (FS)"),
                ShipType::PatrolBoat => write!(f, "Patrol Boat (PC)"),
                ShipType::LandingPlatformDock => write!(f, "Landing Platform Dock (LPD)"),
                ShipType::LandingHelicopterDock => write!(f, "Landing Helicopter Dock (LHD)"),
                ShipType::Submarine => write!(f, "Submarine Classification"),
                ShipType::Research => write!(f, "Research Vessel (AGS)"),
                ShipType::AmphibiousAssault => write!(f, "Amphibious Assault Ship (LHA)"),
                ShipType::Custom(name) => write!(f, "Custom Ship: {}", name),
            },
            VesselType::UUV(_) => write!(f, "Unmanned Underwater Vehicle"),
            VesselType::AUV(_) => write!(f, "Autonomous Underwater Vehicle"),
            VesselType::DSRV(_) => write!(f, "Deep Submergence Rescue Vehicle"),
            VesselType::USV => write!(f, "Unmanned Surface Vehicle"),
            VesselType::Other(name) => write!(f, "Other Vessel: {}", name),
        }
    }
}

impl std::fmt::Display for OperationalStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OperationalStatus::Active => write!(f, "Active"),
            OperationalStatus::Reserve => write!(f, "In Reserve"),
            OperationalStatus::UnderConstruction => write!(f, "Under Construction"),
            OperationalStatus::SeaTrials => write!(f, "Sea Trials"),
            OperationalStatus::Refit => write!(f, "Refit/Overhaul"),
            OperationalStatus::Maintenance => write!(f, "Maintenance"),
            OperationalStatus::Decommissioned => write!(f, "Decommissioned"),
            OperationalStatus::Struck => write!(f, "Struck from Naval Register"),
            OperationalStatus::Scrapped => write!(f, "Scrapped"),
            OperationalStatus::Sunk => write!(f, "Sunk"),
            OperationalStatus::Lost => write!(f, "Lost"),
            OperationalStatus::Captured => write!(f, "Captured"),
            OperationalStatus::Sold => write!(f, "Sold"),
            OperationalStatus::Training => write!(f, "Training"),
        }
    }
} 