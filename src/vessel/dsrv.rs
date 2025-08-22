//! Deep Submergence Rescue Vehicle (DSRV) implementations.
//!
//! This module provides models for deep submergence rescue vehicles used for
//! submarine rescue operations and emergency response.

use serde::{Serialize, Deserialize};
use derive_builder::Builder;
use uuid::Uuid;
use chrono::NaiveDate;

use crate::physics::{Position3D, Orientation, Velocity3D};
use crate::systems::{
    propulsion::{PropulsionSystem, PropulsionType},
    power::PowerPlant,
    sensors::SensorSuite,
    life_support::LifeSupportSystem,
    automation::{AutomationLevel, AutomationSystem},
};
use crate::data::countries::Country;
use crate::vessel::{Vessel, VesselType, DSRVType, OperationalStatus};
use crate::vessel::{Speed, Endurance, CrewComplement, StealthProfile, MaintenanceSchedule};

/// Deep Submergence Rescue Vehicle
#[derive(Debug, Clone, Builder, Serialize, Deserialize)]
#[builder(setter(into))]
pub struct DSRV {
    /// Base vessel information
    pub vessel: Vessel,
    
    /// DSRV specific type
    pub dsrv_type: DSRVType,
    
    /// Maximum operating depth in meters
    pub max_depth_m: u32,
    
    /// Rescue capacity (number of personnel)
    pub rescue_capacity: u32,
    
    /// Maximum speed in knots
    pub max_speed_knots: f64,
    
    /// Endurance in hours
    pub endurance_hours: u32,
    
    /// Docking system type
    pub docking_system: DockingSystem,
    
    /// Life support duration in hours
    pub life_support_hours: u32,
    
    /// Emergency equipment
    pub emergency_equipment: Vec<EmergencyEquipment>,
    
    /// Transport method
    pub transport_method: TransportMethod,
    
    /// Crew size
    pub crew_size: u32,
    
    /// Pressure hull rating in bar
    pub pressure_hull_rating_bar: f64,
    
    /// Emergency ascent capability
    pub emergency_ascent: bool,
    
    /// Rescue chamber capacity
    pub rescue_chamber_capacity: u32,
}

/// Docking system types for DSRVs
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DockingSystem {
    /// Universal docking system
    Universal,
    
    /// NATO standard docking
    NATO,
    
    /// Russian standard docking
    Russian,
    
    /// Chinese standard docking
    Chinese,
    
    /// Custom docking system
    Custom(String),
}

/// Emergency equipment for DSRVs
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EmergencyEquipment {
    /// Medical equipment
    Medical,
    
    /// Cutting tools
    CuttingTools,
    
    /// Lifting equipment
    LiftingEquipment,
    
    /// Emergency air supply
    EmergencyAir,
    
    /// Emergency power
    EmergencyPower,
    
    /// Communication equipment
    Communication,
    
    /// Decompression chamber
    DecompressionChamber,
    
    /// Emergency food and water
    EmergencySupplies,
    
    /// Rescue basket
    RescueBasket,
    
    /// Custom equipment
    Custom(String),
}

/// Transport methods for DSRVs
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TransportMethod {
    /// Self-propelled
    SelfPropelled,
    
    /// Submarine-carried
    SubmarineCarried,
    
    /// Ship-carried
    ShipCarried,
    
    /// Aircraft-transportable
    AircraftTransportable,
    
    /// Truck-transportable
    TruckTransportable,
}

impl DSRV {
    /// Create a new DSRV builder
    pub fn builder() -> DSRVBuilder {
        DSRVBuilder::default()
    }
    
    /// Create a submarine rescue DSRV
    pub fn submarine_rescue(name: String, country: Country) -> Self {
        let vessel = Vessel::builder()
            .name(name)
            .country(country)
            .vessel_type(VesselType::DSRV(DSRVType::SubmarineRescue))
            .length_m(15.0)
            .displacement_tons(35u32)
            .build()
            .unwrap();
            
        DSRVBuilder::default()
            .vessel(vessel)
            .dsrv_type(DSRVType::SubmarineRescue)
            .max_depth_m(1500u32)
            .rescue_capacity(24u32)
            .max_speed_knots(8.0)
            .endurance_hours(72u32)
            .docking_system(DockingSystem::Universal)
            .life_support_hours(96u32)
            .emergency_equipment(vec![
                EmergencyEquipment::Medical,
                EmergencyEquipment::CuttingTools,
                EmergencyEquipment::EmergencyAir,
                EmergencyEquipment::Communication,
                EmergencyEquipment::DecompressionChamber,
                EmergencyEquipment::EmergencySupplies
            ])
            .transport_method(TransportMethod::ShipCarried)
            .crew_size(3u32)
            .pressure_hull_rating_bar(150.0)
            .emergency_ascent(true)
            .rescue_chamber_capacity(12u32)
            .build()
            .unwrap()
    }
    
    /// Create a deep sea rescue DSRV
    pub fn deep_sea_rescue(name: String, country: Country) -> Self {
        let vessel = Vessel::builder()
            .name(name)
            .country(country)
            .vessel_type(VesselType::DSRV(DSRVType::DeepSeaRescue))
            .length_m(20.0)
            .displacement_tons(50u32)
            .build()
            .unwrap();
            
        DSRVBuilder::default()
            .vessel(vessel)
            .dsrv_type(DSRVType::DeepSeaRescue)
            .max_depth_m(6000u32)
            .rescue_capacity(12u32)
            .max_speed_knots(6.0)
            .endurance_hours(48u32)
            .docking_system(DockingSystem::Universal)
            .life_support_hours(72u32)
            .emergency_equipment(vec![
                EmergencyEquipment::Medical,
                EmergencyEquipment::CuttingTools,
                EmergencyEquipment::LiftingEquipment,
                EmergencyEquipment::EmergencyAir,
                EmergencyEquipment::EmergencyPower,
                EmergencyEquipment::Communication,
                EmergencyEquipment::RescueBasket
            ])
            .transport_method(TransportMethod::SelfPropelled)
            .crew_size(4u32)
            .pressure_hull_rating_bar(600.0)
            .emergency_ascent(true)
            .rescue_chamber_capacity(6u32)
            .build()
            .unwrap()
    }
    
    /// Create an emergency response DSRV
    pub fn emergency_response(name: String, country: Country) -> Self {
        let vessel = Vessel::builder()
            .name(name)
            .country(country)
            .vessel_type(VesselType::DSRV(DSRVType::EmergencyResponse))
            .length_m(12.0)
            .displacement_tons(25u32)
            .build()
            .unwrap();
            
        DSRVBuilder::default()
            .vessel(vessel)
            .dsrv_type(DSRVType::EmergencyResponse)
            .max_depth_m(1000u32)
            .rescue_capacity(8u32)
            .max_speed_knots(12.0)
            .endurance_hours(24u32)
            .docking_system(DockingSystem::Universal)
            .life_support_hours(48u32)
            .emergency_equipment(vec![
                EmergencyEquipment::Medical,
                EmergencyEquipment::EmergencyAir,
                EmergencyEquipment::Communication,
                EmergencyEquipment::EmergencySupplies,
                EmergencyEquipment::RescueBasket
            ])
            .transport_method(TransportMethod::AircraftTransportable)
            .crew_size(2u32)
            .pressure_hull_rating_bar(100.0)
            .emergency_ascent(true)
            .rescue_chamber_capacity(4u32)
            .build()
            .unwrap()
    }
    
    /// Get the DSRV's current position
    pub fn position(&self) -> Position3D {
        self.vessel.position
    }
    
    /// Get the DSRV's current orientation
    pub fn orientation(&self) -> Orientation {
        self.vessel.orientation
    }
    
    /// Get the DSRV's current velocity
    pub fn velocity(&self) -> Velocity3D {
        self.vessel.velocity
    }
    
    /// Check if DSRV can operate at given depth
    pub fn can_operate_at_depth(&self, depth_m: f64) -> bool {
        depth_m <= self.max_depth_m as f64
    }
    
    /// Check if DSRV can rescue given number of personnel
    pub fn can_rescue(&self, personnel_count: u32) -> bool {
        personnel_count <= self.rescue_capacity
    }
    
    /// Check if DSRV has sufficient life support
    pub fn has_life_support(&self, hours_required: f64) -> bool {
        hours_required <= self.life_support_hours as f64
    }
    
    /// Check if DSRV has specific emergency equipment
    pub fn has_equipment(&self, equipment: &EmergencyEquipment) -> bool {
        self.emergency_equipment.contains(equipment)
    }
    
    /// Check if DSRV can dock with given system
    pub fn can_dock_with(&self, docking_system: &DockingSystem) -> bool {
        self.docking_system == *docking_system || 
        self.docking_system == DockingSystem::Universal ||
        *docking_system == DockingSystem::Universal
    }
    
    /// Calculate rescue mission duration
    pub fn calculate_mission_duration(&self, depth_m: f64, personnel_count: u32) -> Option<f64> {
        if !self.can_operate_at_depth(depth_m) || !self.can_rescue(personnel_count) {
            return None;
        }
        
        // Base mission time includes descent, docking, rescue, and ascent
        let base_time = 2.0; // hours
        let depth_factor = depth_m / 1000.0; // Additional time for deeper operations
        let personnel_factor = personnel_count as f64 / self.rescue_capacity as f64;
        
        Some(base_time + depth_factor + personnel_factor)
    }
}

impl Default for DSRV {
    fn default() -> Self {
        Self::submarine_rescue("Default DSRV".to_string(), Country::UnitedStates)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_dsrv_creation() {
        let dsrv = DSRV::submarine_rescue("Test Rescue DSRV".to_string(), Country::UnitedStates);
        assert_eq!(dsrv.dsrv_type, DSRVType::SubmarineRescue);
        assert!(dsrv.can_operate_at_depth(1000.0));
        assert!(dsrv.can_rescue(20));
    }
    
    #[test]
    fn test_dsrv_capabilities() {
        let dsrv = DSRV::deep_sea_rescue("Test Deep Sea DSRV".to_string(), Country::UnitedStates);
        assert!(dsrv.can_operate_at_depth(5000.0));
        assert!(!dsrv.can_operate_at_depth(7000.0));
        assert!(dsrv.has_equipment(&EmergencyEquipment::Medical));
        assert!(dsrv.can_dock_with(&DockingSystem::Universal));
    }
    
    #[test]
    fn test_mission_duration() {
        let dsrv = DSRV::submarine_rescue("Test DSRV".to_string(), Country::UnitedStates);
        let duration = dsrv.calculate_mission_duration(500.0, 12);
        assert!(duration.is_some());
        assert!(duration.unwrap() > 2.0);
        
        let invalid_duration = dsrv.calculate_mission_duration(2000.0, 12);
        assert!(invalid_duration.is_none());
    }
}
