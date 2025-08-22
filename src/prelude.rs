//! Prelude module for convenient imports.
//!
//! This module re-exports commonly used types and functions from the library,
//! allowing users to import everything they need with a single import statement.

// Core vessel types
pub use crate::vessel::{
    Vessel, VesselType, OperationalStatus,
    SubmarineType, ShipType,
    Submarine, Ship
};

// System types
pub use crate::systems::{
    propulsion::{PropulsionSystem, PropulsionType, Engine, EngineStatus, Thruster, ThrusterLocation},
    power::PowerPlant,
    hull::Hull,
    sensors::SensorSuite,
    life_support::LifeSupportSystem,
    automation::{AutomationLevel, AutomationSystem},
};

// Physics types
pub use crate::physics::{
    Position3D, Orientation, Velocity3D,
    buoyancy::BuoyancyModel,
};

// Data types
// Data types are re-exported below

// Re-export builder macros for vessel types
#[cfg(feature = "builders")]
pub use derive_builder::Builder;

// Conditionally re-export simulation types when the 'simulation' feature is enabled
#[cfg(feature = "simulation")]
pub use crate::simulation::{Simulation, SimulationBuilder};

// Conditionally re-export visualization types when the 'visualization' feature is enabled
#[cfg(feature = "visualization")]
pub use crate::visualization::{Visualizer, VisualizationOptions};

// Re-export catalog access
pub use crate::catalogs::VesselCatalog;

// Re-export country and location enums
pub use crate::data::countries::Country;
pub use crate::data::locations::Location;

// Re-export system types
pub use crate::systems::communications::CommunicationSystem;
pub use crate::systems::sensors::{Sonar, SonarType};
pub use crate::systems::weapons::{WeaponSystem, TorpedoTube, TorpedoSize};

// Standard library re-exports
pub use std::time::Duration;
pub use std::collections::{HashMap, HashSet};
pub use std::sync::Arc;

// Re-export builder macros
#[macro_export]
macro_rules! submarine {
    (name: $name:expr, country: $country:expr, $(type: $type:expr,)? $(class: $class:expr,)? $(length: $length:expr,)? $(displacement: $displacement:expr,)? $(max_depth: $max_depth:expr,)? $(max_speed: $max_speed:expr,)? $(,)?) => {{
        let mut builder = $crate::vessel::submarine::Submarine::builder()
            .name($name)
            .country($country);
        
        $(builder = builder.vessel_type($type);)?
        $(builder = builder.class($class);)?
        $(builder = builder.length_m($length);)?
        $(builder = builder.displacement_tons($displacement);)?
        $(builder = builder.max_depth_m(Some($max_depth));)?
        $(builder = builder.max_speed_knots($max_speed);)?
        
        builder.build().expect("Failed to build submarine")
    }};
}

#[macro_export]
macro_rules! uuv {
    (name: $name:expr, country: $country:expr, $(type: $type:expr,)? $(length: $length:expr,)? $(endurance_days: $endurance:expr,)? $(max_depth: $max_depth:expr,)? $(max_speed: $max_speed:expr,)? $(,)?) => {{
        let mut builder = $crate::vessel::uuv::UUV::builder()
            .name($name)
            .country($country);
        
        $(builder = builder.uuv_type($type);)?
        $(builder = builder.length_m($length);)?
        $(builder = builder.endurance_days($endurance);)?
        $(builder = builder.max_depth_m(Some($max_depth));)?
        $(builder = builder.max_speed_knots($max_speed);)?
        
        builder.build().expect("Failed to build UUV")
    }};
} 