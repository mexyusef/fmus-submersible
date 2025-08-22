//! Autonomous Underwater Vehicle (AUV) implementations.
//!
//! This module provides models for various types of autonomous underwater vehicles,
//! including research, mapping, environmental monitoring, and deep sea exploration AUVs.

use serde::{Serialize, Deserialize};
use derive_builder::Builder;
use uuid::Uuid;
use chrono::NaiveDate;

use crate::physics::{Position3D, Orientation, Velocity3D};
use crate::systems::{
    propulsion::{PropulsionSystem, PropulsionType},
    power::PowerPlant,
    sensors::SensorSuite,
    automation::{AutomationLevel, AutomationSystem},
};
use crate::data::countries::Country;
use crate::vessel::{Vessel, VesselType, AUVType, OperationalStatus};
use crate::vessel::{Speed, Endurance, CrewComplement, StealthProfile, MaintenanceSchedule};

/// Autonomous Underwater Vehicle
#[derive(Debug, Clone, Builder, Serialize, Deserialize)]
#[builder(setter(into))]
pub struct AUV {
    /// Base vessel information
    pub vessel: Vessel,
    
    /// AUV specific type
    pub auv_type: AUVType,
    
    /// Maximum operating depth in meters
    pub max_depth_m: u32,
    
    /// Endurance in hours
    pub endurance_hours: u32,
    
    /// Maximum speed in knots
    pub max_speed_knots: f64,
    
    /// Scientific payload capacity in kg
    pub payload_capacity_kg: u32,
    
    /// Data storage capacity in GB
    pub data_storage_gb: u32,
    
    /// Survey range in km
    pub survey_range_km: f64,
    
    /// Navigation system type
    pub navigation_system: NavigationSystem,
    
    /// Scientific instruments
    pub instruments: Vec<ScientificInstrument>,
    
    /// Mission duration in hours
    pub mission_duration_hours: u32,
    
    /// Operating temperature range
    pub operating_temp_range: (f64, f64),
    
    /// Pressure rating in bar
    pub pressure_rating_bar: f64,
}

/// Navigation system types for AUVs
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum NavigationSystem {
    /// Inertial navigation system
    INS,
    
    /// Doppler velocity log
    DVL,
    
    /// Long baseline acoustic positioning
    LBL,
    
    /// Ultra-short baseline positioning
    USBL,
    
    /// GPS surface positioning
    GPS,
    
    /// Hybrid navigation system
    Hybrid(Vec<NavigationSystem>),
}

/// Scientific instruments for AUVs
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ScientificInstrument {
    /// Conductivity, temperature, depth sensor
    CTD,
    
    /// Side-scan sonar
    SideScanSonar,
    
    /// Multibeam echosounder
    MultibeamSonar,
    
    /// Sub-bottom profiler
    SubBottomProfiler,
    
    /// Water sampling system
    WaterSampler,
    
    /// Sediment sampling system
    SedimentSampler,
    
    /// Underwater camera
    Camera,
    
    /// Magnetometer
    Magnetometer,
    
    /// Current profiler
    CurrentProfiler,
    
    /// Chemical sensors
    ChemicalSensors,
    
    /// Biological sensors
    BiologicalSensors,
    
    /// Custom instrument
    Custom(String),
}

impl AUV {
    /// Create a new AUV builder
    pub fn builder() -> AUVBuilder {
        AUVBuilder::default()
    }
    
    /// Create a research AUV
    pub fn research(name: String, country: Country) -> Self {
        let vessel = Vessel::builder()
            .name(name)
            .country(country)
            .vessel_type(VesselType::AUV(AUVType::Research))
            .length_m(4.0)
            .displacement_tons(1u32)
            .build()
            .unwrap();
            
        AUVBuilder::default()
            .vessel(vessel)
            .auv_type(AUVType::Research)
            .max_depth_m(6000u32)
            .endurance_hours(48u32)
            .max_speed_knots(8.0)
            .payload_capacity_kg(100u32)
            .data_storage_gb(1000u32)
            .survey_range_km(100.0)
            .navigation_system(NavigationSystem::Hybrid(vec![
                NavigationSystem::INS,
                NavigationSystem::DVL,
                NavigationSystem::USBL
            ]))
            .instruments(vec![
                ScientificInstrument::CTD,
                ScientificInstrument::Camera,
                ScientificInstrument::WaterSampler,
                ScientificInstrument::ChemicalSensors
            ])
            .mission_duration_hours(24u32)
            .operating_temp_range((-2.0, 35.0))
            .pressure_rating_bar(600.0)
            .build()
            .unwrap()
    }
    
    /// Create a mapping AUV
    pub fn mapping(name: String, country: Country) -> Self {
        let vessel = Vessel::builder()
            .name(name)
            .country(country)
            .vessel_type(VesselType::AUV(AUVType::Mapping))
            .length_m(5.0)
            .displacement_tons(2u32)
            .build()
            .unwrap();
            
        AUVBuilder::default()
            .vessel(vessel)
            .auv_type(AUVType::Mapping)
            .max_depth_m(4000u32)
            .endurance_hours(72u32)
            .max_speed_knots(6.0)
            .payload_capacity_kg(150u32)
            .data_storage_gb(2000u32)
            .survey_range_km(200.0)
            .navigation_system(NavigationSystem::Hybrid(vec![
                NavigationSystem::INS,
                NavigationSystem::DVL,
                NavigationSystem::LBL
            ]))
            .instruments(vec![
                ScientificInstrument::MultibeamSonar,
                ScientificInstrument::SideScanSonar,
                ScientificInstrument::SubBottomProfiler,
                ScientificInstrument::Magnetometer
            ])
            .mission_duration_hours(48u32)
            .operating_temp_range((-2.0, 30.0))
            .pressure_rating_bar(400.0)
            .build()
            .unwrap()
    }
    
    /// Create an environmental monitoring AUV
    pub fn environmental(name: String, country: Country) -> Self {
        let vessel = Vessel::builder()
            .name(name)
            .country(country)
            .vessel_type(VesselType::AUV(AUVType::Environmental))
            .length_m(3.0)
            .displacement_tons(1u32)
            .build()
            .unwrap();
            
        AUVBuilder::default()
            .vessel(vessel)
            .auv_type(AUVType::Environmental)
            .max_depth_m(1000u32)
            .endurance_hours(120u32)
            .max_speed_knots(4.0)
            .payload_capacity_kg(75u32)
            .data_storage_gb(500u32)
            .survey_range_km(50.0)
            .navigation_system(NavigationSystem::Hybrid(vec![
                NavigationSystem::INS,
                NavigationSystem::GPS
            ]))
            .instruments(vec![
                ScientificInstrument::CTD,
                ScientificInstrument::ChemicalSensors,
                ScientificInstrument::BiologicalSensors,
                ScientificInstrument::CurrentProfiler,
                ScientificInstrument::WaterSampler
            ])
            .mission_duration_hours(96u32)
            .operating_temp_range((0.0, 40.0))
            .pressure_rating_bar(100.0)
            .build()
            .unwrap()
    }
    
    /// Create a deep sea exploration AUV
    pub fn deep_sea(name: String, country: Country) -> Self {
        let vessel = Vessel::builder()
            .name(name)
            .country(country)
            .vessel_type(VesselType::AUV(AUVType::DeepSea))
            .length_m(6.0)
            .displacement_tons(3u32)
            .build()
            .unwrap();
            
        AUVBuilder::default()
            .vessel(vessel)
            .auv_type(AUVType::DeepSea)
            .max_depth_m(11000u32)
            .endurance_hours(24u32)
            .max_speed_knots(5.0)
            .payload_capacity_kg(200u32)
            .data_storage_gb(1500u32)
            .survey_range_km(25.0)
            .navigation_system(NavigationSystem::Hybrid(vec![
                NavigationSystem::INS,
                NavigationSystem::DVL,
                NavigationSystem::USBL
            ]))
            .instruments(vec![
                ScientificInstrument::Camera,
                ScientificInstrument::CTD,
                ScientificInstrument::SedimentSampler,
                ScientificInstrument::WaterSampler,
                ScientificInstrument::MultibeamSonar
            ])
            .mission_duration_hours(12u32)
            .operating_temp_range((1.0, 4.0))
            .pressure_rating_bar(1100.0)
            .build()
            .unwrap()
    }
    
    /// Get the AUV's current position
    pub fn position(&self) -> Position3D {
        self.vessel.position
    }
    
    /// Get the AUV's current orientation
    pub fn orientation(&self) -> Orientation {
        self.vessel.orientation
    }
    
    /// Get the AUV's current velocity
    pub fn velocity(&self) -> Velocity3D {
        self.vessel.velocity
    }
    
    /// Check if AUV can operate at given depth
    pub fn can_operate_at_depth(&self, depth_m: f64) -> bool {
        depth_m <= self.max_depth_m as f64
    }
    
    /// Check if AUV has remaining endurance
    pub fn has_endurance(&self, hours_required: f64) -> bool {
        hours_required <= self.endurance_hours as f64
    }
    
    /// Check if payload can be carried
    pub fn can_carry_payload(&self, payload_kg: f64) -> bool {
        payload_kg <= self.payload_capacity_kg as f64
    }
    
    /// Check if AUV can operate in given temperature
    pub fn can_operate_at_temperature(&self, temp_c: f64) -> bool {
        temp_c >= self.operating_temp_range.0 && temp_c <= self.operating_temp_range.1
    }
    
    /// Check if AUV can operate at given pressure
    pub fn can_operate_at_pressure(&self, pressure_bar: f64) -> bool {
        pressure_bar <= self.pressure_rating_bar
    }
    
    /// Check if AUV has specific instrument
    pub fn has_instrument(&self, instrument: &ScientificInstrument) -> bool {
        self.instruments.contains(instrument)
    }
}

impl Default for AUV {
    fn default() -> Self {
        Self::research("Default AUV".to_string(), Country::UnitedStates)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_auv_creation() {
        let auv = AUV::research("Test Research AUV".to_string(), Country::UnitedStates);
        assert_eq!(auv.auv_type, AUVType::Research);
        assert!(auv.can_operate_at_depth(5000.0));
        assert!(auv.has_instrument(&ScientificInstrument::CTD));
    }
    
    #[test]
    fn test_auv_capabilities() {
        let auv = AUV::deep_sea("Test Deep Sea AUV".to_string(), Country::UnitedStates);
        assert!(auv.can_operate_at_depth(10000.0));
        assert!(!auv.can_operate_at_depth(12000.0));
        assert!(auv.can_operate_at_temperature(2.0));
        assert!(!auv.can_operate_at_temperature(10.0));
    }
}
