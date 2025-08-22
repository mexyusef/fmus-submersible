//! Unmanned Underwater Vehicle (UUV) implementations.
//!
//! This module provides models for various types of unmanned underwater vehicles,
//! including combat, mine warfare, intelligence, and surveillance UUVs.

use serde::{Serialize, Deserialize};
use derive_builder::Builder;
use uuid::Uuid;
use chrono::NaiveDate;

use crate::physics::{Position3D, Orientation, Velocity3D};
use crate::systems::{
    propulsion::{PropulsionSystem, PropulsionType},
    power::PowerPlant,
    sensors::SensorSuite,
    weapons::WeaponSystem,
    communications::CommunicationSystem,
    automation::{AutomationLevel, AutomationSystem},
};
use crate::data::countries::Country;
use crate::vessel::{Vessel, VesselType, UUVType, OperationalStatus};
use crate::vessel::{Speed, Endurance, CrewComplement, StealthProfile, MaintenanceSchedule};

/// Unmanned Underwater Vehicle
#[derive(Debug, Clone, Builder, Serialize, Deserialize)]
#[builder(setter(into))]
pub struct UUV {
    /// Base vessel information
    pub vessel: Vessel,
    
    /// UUV specific type
    pub uuv_type: UUVType,
    
    /// Maximum operating depth in meters
    pub max_depth_m: u32,
    
    /// Endurance in hours
    pub endurance_hours: u32,
    
    /// Maximum speed in knots
    pub max_speed_knots: f64,
    
    /// Payload capacity in kg
    pub payload_capacity_kg: u32,
    
    /// Communication range in km
    pub communication_range_km: f64,
    
    /// Autonomous operation capability
    pub autonomous_operation: bool,
    
    /// Recovery method
    pub recovery_method: RecoveryMethod,
    
    /// Launch platform compatibility
    pub launch_platforms: Vec<LaunchPlatform>,
    
    /// Mission duration in hours
    pub mission_duration_hours: u32,
    
    /// Navigation accuracy in meters
    pub navigation_accuracy_m: f64,
}

/// UUV recovery methods
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RecoveryMethod {
    /// Surface recovery
    Surface,
    
    /// Underwater recovery
    Underwater,
    
    /// Net recovery
    Net,
    
    /// Crane recovery
    Crane,
    
    /// Docking recovery
    Docking,
    
    /// Self-recovery
    SelfRecovery,
}

/// Launch platform types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LaunchPlatform {
    /// Submarine launch
    Submarine,
    
    /// Surface ship launch
    SurfaceShip,
    
    /// Shore-based launch
    Shore,
    
    /// Aircraft launch
    Aircraft,
    
    /// Underwater launch
    Underwater,
}

impl UUV {
    /// Create a new UUV builder
    pub fn builder() -> UUVBuilder {
        UUVBuilder::default()
    }
    
    /// Create a combat UUV
    pub fn combat(name: String, country: Country) -> Self {
        let vessel = Vessel::builder()
            .name(name)
            .country(country)
            .vessel_type(VesselType::UUV(UUVType::Combat))
            .length_m(6.0)
            .displacement_tons(2u32)
            .build()
            .unwrap();
            
        UUVBuilder::default()
            .vessel(vessel)
            .uuv_type(UUVType::Combat)
            .max_depth_m(300u32)
            .endurance_hours(24u32)
            .max_speed_knots(25.0)
            .payload_capacity_kg(200u32)
            .communication_range_km(50.0)
            .autonomous_operation(true)
            .recovery_method(RecoveryMethod::Underwater)
            .launch_platforms(vec![LaunchPlatform::Submarine, LaunchPlatform::SurfaceShip])
            .mission_duration_hours(12u32)
            .navigation_accuracy_m(5.0)
            .build()
            .unwrap()
    }
    
    /// Create a mine warfare UUV
    pub fn mine_warfare(name: String, country: Country) -> Self {
        let vessel = Vessel::builder()
            .name(name)
            .country(country)
            .vessel_type(VesselType::UUV(UUVType::MineWarfare))
            .length_m(4.0)
            .displacement_tons(1u32)
            .build()
            .unwrap();
            
        UUVBuilder::default()
            .vessel(vessel)
            .uuv_type(UUVType::MineWarfare)
            .max_depth_m(200u32)
            .endurance_hours(48u32)
            .max_speed_knots(15.0)
            .payload_capacity_kg(100u32)
            .communication_range_km(20.0)
            .autonomous_operation(true)
            .recovery_method(RecoveryMethod::Surface)
            .launch_platforms(vec![LaunchPlatform::SurfaceShip, LaunchPlatform::Shore])
            .mission_duration_hours(24u32)
            .navigation_accuracy_m(2.0)
            .build()
            .unwrap()
    }
    
    /// Create an intelligence gathering UUV
    pub fn intelligence(name: String, country: Country) -> Self {
        let vessel = Vessel::builder()
            .name(name)
            .country(country)
            .vessel_type(VesselType::UUV(UUVType::Intelligence))
            .length_m(8.0)
            .displacement_tons(3u32)
            .build()
            .unwrap();
            
        UUVBuilder::default()
            .vessel(vessel)
            .uuv_type(UUVType::Intelligence)
            .max_depth_m(500u32)
            .endurance_hours(72u32)
            .max_speed_knots(20.0)
            .payload_capacity_kg(300u32)
            .communication_range_km(100.0)
            .autonomous_operation(true)
            .recovery_method(RecoveryMethod::Underwater)
            .launch_platforms(vec![LaunchPlatform::Submarine])
            .mission_duration_hours(48u32)
            .navigation_accuracy_m(1.0)
            .build()
            .unwrap()
    }
    
    /// Create a surveillance UUV
    pub fn surveillance(name: String, country: Country) -> Self {
        let vessel = Vessel::builder()
            .name(name)
            .country(country)
            .vessel_type(VesselType::UUV(UUVType::Surveillance))
            .length_m(5.0)
            .displacement_tons(1u32)
            .build()
            .unwrap();
            
        UUVBuilder::default()
            .vessel(vessel)
            .uuv_type(UUVType::Surveillance)
            .max_depth_m(400u32)
            .endurance_hours(96u32)
            .max_speed_knots(12.0)
            .payload_capacity_kg(150u32)
            .communication_range_km(75.0)
            .autonomous_operation(true)
            .recovery_method(RecoveryMethod::Surface)
            .launch_platforms(vec![LaunchPlatform::SurfaceShip, LaunchPlatform::Shore, LaunchPlatform::Aircraft])
            .mission_duration_hours(72u32)
            .navigation_accuracy_m(3.0)
            .build()
            .unwrap()
    }
    
    /// Get the UUV's current position
    pub fn position(&self) -> Position3D {
        self.vessel.position
    }
    
    /// Get the UUV's current orientation
    pub fn orientation(&self) -> Orientation {
        self.vessel.orientation
    }
    
    /// Get the UUV's current velocity
    pub fn velocity(&self) -> Velocity3D {
        self.vessel.velocity
    }
    
    /// Check if UUV can operate at given depth
    pub fn can_operate_at_depth(&self, depth_m: f64) -> bool {
        depth_m <= self.max_depth_m as f64
    }
    
    /// Check if UUV has remaining endurance
    pub fn has_endurance(&self, hours_required: f64) -> bool {
        hours_required <= self.endurance_hours as f64
    }
    
    /// Check if payload can be carried
    pub fn can_carry_payload(&self, payload_kg: f64) -> bool {
        payload_kg <= self.payload_capacity_kg as f64
    }
    
    /// Check if UUV can communicate at given range
    pub fn can_communicate_at_range(&self, range_km: f64) -> bool {
        range_km <= self.communication_range_km
    }
}

impl Default for UUV {
    fn default() -> Self {
        Self::surveillance("Default UUV".to_string(), Country::UnitedStates)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_uuv_creation() {
        let uuv = UUV::combat("Test Combat UUV".to_string(), Country::UnitedStates);
        assert_eq!(uuv.uuv_type, UUVType::Combat);
        assert!(uuv.autonomous_operation);
        assert!(uuv.can_operate_at_depth(200.0));
    }
    
    #[test]
    fn test_uuv_capabilities() {
        let uuv = UUV::intelligence("Test Intel UUV".to_string(), Country::UnitedStates);
        assert!(uuv.can_carry_payload(250.0));
        assert!(!uuv.can_carry_payload(350.0));
        assert!(uuv.can_communicate_at_range(50.0));
        assert!(!uuv.can_communicate_at_range(150.0));
    }
}
