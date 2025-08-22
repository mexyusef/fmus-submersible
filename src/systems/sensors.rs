//! Sensor systems for underwater vessels.
//!
//! This module defines the various sensor systems used by underwater vessels,
//! including sonar, radar, electronic support measures, and navigation sensors.

use serde::{Serialize, Deserialize};
use strum_macros::{Display, EnumString};
use crate::physics::Position3D;

/// Complete sensor suite for a vessel
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SensorSuite {
    /// Sonar systems
    pub sonars: Vec<Sonar>,
    
    /// Radar systems (when surfaced)
    pub radars: Option<Vec<Radar>>,
    
    /// Electronic support measures
    pub electronic_support: Option<ElectronicSupportMeasures>,
    
    /// Optical sensors
    pub optical_sensors: Vec<OpticalSensor>,
    
    /// Environmental sensors
    pub environmental_sensors: Vec<EnvironmentalSensor>,
    
    /// Navigation sensors
    pub navigation_sensors: Vec<NavigationSensor>,
}

/// Sonar system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sonar {
    /// Type of sonar
    pub sonar_type: SonarType,
    
    /// Model designation
    pub model: String,
    
    /// Operating frequency range
    pub frequency_range: FrequencyRange,
    
    /// Power output in watts
    pub power_output_w: f64,
    
    /// Maximum detection range in meters
    pub detection_range_m: f64,
    
    /// Sensitivity rating
    pub sensitivity: f64,
    
    /// Beam width in degrees
    pub beam_width_degrees: f64,
    
    /// Processing modes available
    pub processing_modes: Vec<SonarProcessingMode>,
    
    /// Current operational status
    pub status: SensorStatus,
}

/// Types of sonar systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum SonarType {
    /// Active low frequency sonar
    ActiveLowFrequency,
    
    /// Active high frequency sonar
    ActiveHighFrequency,
    
    /// Passive towed array sonar
    PassiveTowed,
    
    /// Passive hull-mounted sonar
    PassiveHull,
    
    /// Side-scanning sonar
    SideScanning,
    
    /// Synthetic aperture sonar
    Synthetic,
    
    /// Mine detection sonar
    MineDetection,
    
    /// Custom sonar type
    Other(String),
}

/// Sonar processing modes
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum SonarProcessingMode {
    /// Passive listening mode
    Passive,
    
    /// Active ping mode
    Active,
    
    /// Target tracking mode
    Tracking,
    
    /// Classification mode
    Classification,
    
    /// Mine hunting mode
    MineHunting,
    
    /// Communication mode
    Communication,
}

/// Frequency range specification
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrequencyRange {
    /// Minimum frequency in Hz
    pub min_hz: f64,
    
    /// Maximum frequency in Hz
    pub max_hz: f64,
}

/// Radar system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Radar {
    /// Type of radar
    pub radar_type: RadarType,
    
    /// Model designation
    pub model: String,
    
    /// Operating frequency in GHz
    pub frequency_ghz: f64,
    
    /// Maximum range in kilometers
    pub max_range_km: f64,
    
    /// Power output in watts
    pub power_output_w: f64,
    
    /// Current status
    pub status: SensorStatus,
}

/// Types of radar systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum RadarType {
    /// Surface search radar
    SurfaceSearch,
    
    /// Air search radar
    AirSearch,
    
    /// Navigation radar
    Navigation,
    
    /// Fire control radar
    FireControl,
    
    /// Custom radar type
    Other(String),
}

/// Electronic Support Measures (ESM)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ElectronicSupportMeasures {
    /// Frequency coverage range
    pub frequency_range: FrequencyRange,
    
    /// Sensitivity in dBm
    pub sensitivity_dbm: f64,
    
    /// Direction finding capability
    pub direction_finding: bool,
    
    /// Signal analysis capabilities
    pub signal_analysis: Vec<SignalAnalysisCapability>,
    
    /// Current status
    pub status: SensorStatus,
}

/// Signal analysis capabilities
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum SignalAnalysisCapability {
    /// Radar signal analysis
    RadarAnalysis,
    
    /// Communication signal analysis
    CommunicationAnalysis,
    
    /// Electronic warfare signal analysis
    ElectronicWarfareAnalysis,
    
    /// Custom analysis capability
    Other(String),
}

/// Optical sensor systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OpticalSensor {
    /// Type of optical sensor
    pub sensor_type: OpticalSensorType,
    
    /// Model designation
    pub model: String,
    
    /// Field of view in degrees
    pub field_of_view_degrees: f64,
    
    /// Maximum range in meters
    pub max_range_m: f64,
    
    /// Low light capability
    pub low_light_capable: bool,
    
    /// Thermal imaging capability
    pub thermal_imaging: bool,
    
    /// Current status
    pub status: SensorStatus,
}

/// Types of optical sensors
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum OpticalSensorType {
    /// Periscope
    Periscope,
    
    /// Photonics mast
    PhotonicsMast,
    
    /// Thermal camera
    ThermalCamera,
    
    /// Night vision camera
    NightVision,
    
    /// Laser rangefinder
    LaserRangefinder,
    
    /// Custom optical sensor
    Other(String),
}

/// Environmental sensors
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnvironmentalSensor {
    /// Type of environmental sensor
    pub sensor_type: EnvironmentalSensorType,
    
    /// Measurement range
    pub measurement_range: MeasurementRange,
    
    /// Accuracy rating
    pub accuracy: f64,
    
    /// Current status
    pub status: SensorStatus,
}

/// Types of environmental sensors
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum EnvironmentalSensorType {
    /// Water temperature sensor
    WaterTemperature,
    
    /// Salinity sensor
    Salinity,
    
    /// Pressure sensor
    Pressure,
    
    /// Current meter
    CurrentMeter,
    
    /// Sound velocity profiler
    SoundVelocityProfiler,
    
    /// Custom environmental sensor
    Other(String),
}

/// Measurement range for sensors
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MeasurementRange {
    /// Minimum measurable value
    pub min_value: f64,
    
    /// Maximum measurable value
    pub max_value: f64,
    
    /// Units of measurement
    pub units: String,
}

/// Navigation sensors
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NavigationSensor {
    /// Type of navigation sensor
    pub sensor_type: NavigationSensorType,
    
    /// Accuracy in meters
    pub accuracy_m: f64,
    
    /// Update rate in Hz
    pub update_rate_hz: f64,
    
    /// Current status
    pub status: SensorStatus,
}

/// Types of navigation sensors
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum NavigationSensorType {
    /// Global Positioning System
    GPS,
    
    /// Inertial Navigation System
    INS,
    
    /// Doppler Velocity Log
    DVL,
    
    /// Magnetic compass
    MagneticCompass,
    
    /// Gyrocompass
    Gyrocompass,
    
    /// Acoustic positioning system
    AcousticPositioning,
    
    /// Custom navigation sensor
    Other(String),
}

/// Sensor operational status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Display, EnumString)]
pub enum SensorStatus {
    /// Sensor is operational
    Operational,
    
    /// Sensor is in standby mode
    Standby,
    
    /// Sensor is offline for maintenance
    Maintenance,
    
    /// Sensor has failed
    Failed,
    
    /// Sensor is being calibrated
    Calibrating,
}

impl SensorSuite {
    /// Create a basic sensor suite
    pub fn basic() -> Self {
        Self {
            sonars: vec![
                Sonar::passive_hull("AN/BQQ-10", 1000.0, 20000.0),
                Sonar::active_sonar("AN/BQS-15", 5000.0, 10000.0),
            ],
            radars: Some(vec![
                Radar::surface_search("AN/BPS-16", 9.0, 50.0, 25000.0),
            ]),
            electronic_support: Some(ElectronicSupportMeasures::basic()),
            optical_sensors: vec![
                OpticalSensor::periscope("Type 18", 360.0, 15000.0),
            ],
            environmental_sensors: vec![
                EnvironmentalSensor::water_temperature(),
                EnvironmentalSensor::salinity(),
            ],
            navigation_sensors: vec![
                NavigationSensor::gps(3.0, 1.0),
                NavigationSensor::ins(10.0, 100.0),
            ],
        }
    }
    
    /// Get all active sonars
    pub fn active_sonars(&self) -> Vec<&Sonar> {
        self.sonars.iter()
            .filter(|s| s.status == SensorStatus::Operational)
            .collect()
    }
    
    /// Get passive sonars only
    pub fn passive_sonars(&self) -> Vec<&Sonar> {
        self.sonars.iter()
            .filter(|s| matches!(s.sonar_type, SonarType::PassiveHull | SonarType::PassiveTowed))
            .filter(|s| s.status == SensorStatus::Operational)
            .collect()
    }
}

impl Sonar {
    /// Create a passive hull sonar
    pub fn passive_hull(model: &str, detection_range_m: f64, sensitivity: f64) -> Self {
        Self {
            sonar_type: SonarType::PassiveHull,
            model: model.to_string(),
            frequency_range: FrequencyRange { min_hz: 10.0, max_hz: 10000.0 },
            power_output_w: 0.0, // Passive sonar doesn't transmit
            detection_range_m,
            sensitivity,
            beam_width_degrees: 360.0,
            processing_modes: vec![SonarProcessingMode::Passive, SonarProcessingMode::Tracking],
            status: SensorStatus::Operational,
        }
    }
    
    /// Create an active sonar
    pub fn active_sonar(model: &str, power_output_w: f64, detection_range_m: f64) -> Self {
        Self {
            sonar_type: SonarType::ActiveHighFrequency,
            model: model.to_string(),
            frequency_range: FrequencyRange { min_hz: 1000.0, max_hz: 50000.0 },
            power_output_w,
            detection_range_m,
            sensitivity: 100.0,
            beam_width_degrees: 30.0,
            processing_modes: vec![
                SonarProcessingMode::Active,
                SonarProcessingMode::Tracking,
                SonarProcessingMode::Classification,
            ],
            status: SensorStatus::Operational,
        }
    }
}

impl Radar {
    /// Create a surface search radar
    pub fn surface_search(model: &str, frequency_ghz: f64, max_range_km: f64, power_output_w: f64) -> Self {
        Self {
            radar_type: RadarType::SurfaceSearch,
            model: model.to_string(),
            frequency_ghz,
            max_range_km,
            power_output_w,
            status: SensorStatus::Operational,
        }
    }
}

impl ElectronicSupportMeasures {
    /// Create basic ESM system
    pub fn basic() -> Self {
        Self {
            frequency_range: FrequencyRange { min_hz: 1e6, max_hz: 40e9 }, // 1 MHz to 40 GHz
            sensitivity_dbm: -80.0,
            direction_finding: true,
            signal_analysis: vec![
                SignalAnalysisCapability::RadarAnalysis,
                SignalAnalysisCapability::CommunicationAnalysis,
            ],
            status: SensorStatus::Operational,
        }
    }
}

impl OpticalSensor {
    /// Create a periscope
    pub fn periscope(model: &str, field_of_view_degrees: f64, max_range_m: f64) -> Self {
        Self {
            sensor_type: OpticalSensorType::Periscope,
            model: model.to_string(),
            field_of_view_degrees,
            max_range_m,
            low_light_capable: true,
            thermal_imaging: false,
            status: SensorStatus::Operational,
        }
    }
}

impl EnvironmentalSensor {
    /// Create a water temperature sensor
    pub fn water_temperature() -> Self {
        Self {
            sensor_type: EnvironmentalSensorType::WaterTemperature,
            measurement_range: MeasurementRange {
                min_value: -5.0,
                max_value: 40.0,
                units: "°C".to_string(),
            },
            accuracy: 0.1,
            status: SensorStatus::Operational,
        }
    }
    
    /// Create a salinity sensor
    pub fn salinity() -> Self {
        Self {
            sensor_type: EnvironmentalSensorType::Salinity,
            measurement_range: MeasurementRange {
                min_value: 0.0,
                max_value: 50.0,
                units: "PSU".to_string(),
            },
            accuracy: 0.01,
            status: SensorStatus::Operational,
        }
    }
}

impl NavigationSensor {
    /// Create a GPS sensor
    pub fn gps(accuracy_m: f64, update_rate_hz: f64) -> Self {
        Self {
            sensor_type: NavigationSensorType::GPS,
            accuracy_m,
            update_rate_hz,
            status: SensorStatus::Operational,
        }
    }
    
    /// Create an INS sensor
    pub fn ins(accuracy_m: f64, update_rate_hz: f64) -> Self {
        Self {
            sensor_type: NavigationSensorType::INS,
            accuracy_m,
            update_rate_hz,
            status: SensorStatus::Operational,
        }
    }
}

impl Default for SensorSuite {
    fn default() -> Self {
        Self::basic()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_sensor_suite_creation() {
        let suite = SensorSuite::basic();
        assert!(!suite.sonars.is_empty());
        assert!(suite.radars.is_some());
        assert!(suite.electronic_support.is_some());
    }
    
    #[test]
    fn test_sonar_creation() {
        let sonar = Sonar::passive_hull("Test Sonar", 5000.0, 100.0);
        assert_eq!(sonar.sonar_type, SonarType::PassiveHull);
        assert_eq!(sonar.detection_range_m, 5000.0);
        assert_eq!(sonar.power_output_w, 0.0);
    }
    
    #[test]
    fn test_active_sonars_filter() {
        let suite = SensorSuite::basic();
        let active_sonars = suite.active_sonars();
        assert!(!active_sonars.is_empty());
    }
}
