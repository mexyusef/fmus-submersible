//! Environmental modeling for underwater simulations.
//!
//! This module provides models for ocean conditions, weather, bathymetry,
//! and other environmental factors that affect underwater vessel operations.

use serde::{Serialize, Deserialize};
use std::time::Duration;
use crate::physics::Position3D;

/// Complete environmental model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Environment {
    /// Ocean conditions
    pub ocean: OceanConditions,
    
    /// Weather conditions (surface)
    pub weather: WeatherConditions,
    
    /// Bathymetry (seafloor depth)
    pub bathymetry: Bathymetry,
    
    /// Acoustic environment
    pub acoustic_environment: AcousticEnvironment,
    
    /// Thermal environment
    pub thermal_environment: ThermalEnvironment,
    
    /// Current simulation time
    pub current_time: Duration,
}

/// Ocean conditions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OceanConditions {
    /// Water temperature profile
    pub temperature_profile: TemperatureProfile,
    
    /// Salinity profile
    pub salinity_profile: SalinityProfile,
    
    /// Current velocity and direction
    pub currents: Vec<OceanCurrent>,
    
    /// Sea state (wave conditions)
    pub sea_state: SeaState,
    
    /// Water density at different depths
    pub density_profile: DensityProfile,
}

/// Temperature profile with depth
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemperatureProfile {
    /// Surface temperature in Celsius
    pub surface_temp_c: f64,
    
    /// Temperature gradient layers
    pub layers: Vec<TemperatureLayer>,
    
    /// Thermocline depth and strength
    pub thermocline: Option<Thermocline>,
}

/// Temperature layer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TemperatureLayer {
    /// Depth range in meters
    pub depth_range: (f64, f64),
    
    /// Temperature at top of layer
    pub temp_top_c: f64,
    
    /// Temperature at bottom of layer
    pub temp_bottom_c: f64,
    
    /// Temperature gradient (°C/m)
    pub gradient_c_per_m: f64,
}

/// Thermocline characteristics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Thermocline {
    /// Depth of thermocline center in meters
    pub depth_m: f64,
    
    /// Thickness of thermocline in meters
    pub thickness_m: f64,
    
    /// Temperature change across thermocline
    pub temp_change_c: f64,
}

/// Salinity profile with depth
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalinityProfile {
    /// Surface salinity in PSU (Practical Salinity Units)
    pub surface_salinity_psu: f64,
    
    /// Salinity layers
    pub layers: Vec<SalinityLayer>,
    
    /// Halocline (salinity gradient layer)
    pub halocline: Option<Halocline>,
}

/// Salinity layer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalinityLayer {
    /// Depth range in meters
    pub depth_range: (f64, f64),
    
    /// Salinity at top of layer
    pub salinity_top_psu: f64,
    
    /// Salinity at bottom of layer
    pub salinity_bottom_psu: f64,
}

/// Halocline characteristics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Halocline {
    /// Depth of halocline center in meters
    pub depth_m: f64,
    
    /// Thickness of halocline in meters
    pub thickness_m: f64,
    
    /// Salinity change across halocline
    pub salinity_change_psu: f64,
}

/// Ocean current
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OceanCurrent {
    /// Depth range affected by this current
    pub depth_range: (f64, f64),
    
    /// Current velocity in m/s
    pub velocity_ms: f64,
    
    /// Current direction in degrees (0 = North)
    pub direction_deg: f64,
    
    /// Current type
    pub current_type: CurrentType,
}

/// Types of ocean currents
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CurrentType {
    /// Surface current
    Surface,
    
    /// Deep water current
    DeepWater,
    
    /// Tidal current
    Tidal,
    
    /// Geostrophic current
    Geostrophic,
    
    /// Custom current type
    Custom(String),
}

/// Sea state conditions
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SeaState {
    /// Sea state number (0-9)
    pub sea_state_number: u8,
    
    /// Significant wave height in meters
    pub significant_wave_height_m: f64,
    
    /// Wave period in seconds
    pub wave_period_s: f64,
    
    /// Wave direction in degrees
    pub wave_direction_deg: f64,
    
    /// Wind speed in m/s
    pub wind_speed_ms: f64,
    
    /// Wind direction in degrees
    pub wind_direction_deg: f64,
}

/// Water density profile
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DensityProfile {
    /// Surface density in kg/m³
    pub surface_density_kg_m3: f64,
    
    /// Density layers
    pub layers: Vec<DensityLayer>,
}

/// Density layer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DensityLayer {
    /// Depth range in meters
    pub depth_range: (f64, f64),
    
    /// Density at top of layer
    pub density_top_kg_m3: f64,
    
    /// Density at bottom of layer
    pub density_bottom_kg_m3: f64,
}

/// Weather conditions at surface
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeatherConditions {
    /// Air temperature in Celsius
    pub air_temperature_c: f64,
    
    /// Atmospheric pressure in hPa
    pub pressure_hpa: f64,
    
    /// Humidity percentage (0-100)
    pub humidity_percent: f64,
    
    /// Visibility in meters
    pub visibility_m: f64,
    
    /// Cloud cover percentage (0-100)
    pub cloud_cover_percent: f64,
    
    /// Precipitation type and intensity
    pub precipitation: Option<Precipitation>,
}

/// Precipitation information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Precipitation {
    /// Type of precipitation
    pub precipitation_type: PrecipitationType,
    
    /// Intensity in mm/hour
    pub intensity_mm_per_hour: f64,
}

/// Types of precipitation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PrecipitationType {
    /// Rain
    Rain,
    
    /// Snow
    Snow,
    
    /// Sleet
    Sleet,
    
    /// Hail
    Hail,
}

/// Bathymetry (seafloor depth) model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Bathymetry {
    /// Average depth in the area
    pub average_depth_m: f64,
    
    /// Maximum depth in the area
    pub maximum_depth_m: f64,
    
    /// Minimum depth in the area
    pub minimum_depth_m: f64,
    
    /// Seafloor type
    pub seafloor_type: SeafloorType,
    
    /// Depth contours
    pub contours: Vec<DepthContour>,
}

/// Types of seafloor
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SeafloorType {
    /// Sand bottom
    Sand,
    
    /// Mud bottom
    Mud,
    
    /// Rock bottom
    Rock,
    
    /// Clay bottom
    Clay,
    
    /// Mixed bottom
    Mixed,
    
    /// Custom seafloor type
    Custom(String),
}

/// Depth contour line
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DepthContour {
    /// Depth of this contour in meters
    pub depth_m: f64,
    
    /// Points defining the contour
    pub points: Vec<Position3D>,
}

/// Acoustic environment characteristics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AcousticEnvironment {
    /// Sound speed profile
    pub sound_speed_profile: Vec<SoundSpeedLayer>,
    
    /// Ambient noise level in dB
    pub ambient_noise_db: f64,
    
    /// Noise sources
    pub noise_sources: Vec<NoiseSource>,
}

/// Sound speed layer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundSpeedLayer {
    /// Depth range in meters
    pub depth_range: (f64, f64),
    
    /// Sound speed at top of layer in m/s
    pub speed_top_ms: f64,
    
    /// Sound speed at bottom of layer in m/s
    pub speed_bottom_ms: f64,
}

/// Noise source in the environment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoiseSource {
    /// Position of noise source
    pub position: Position3D,
    
    /// Noise level in dB
    pub noise_level_db: f64,
    
    /// Frequency spectrum
    pub frequency_hz: f64,
    
    /// Source type
    pub source_type: NoiseSourceType,
}

/// Types of noise sources
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NoiseSourceType {
    /// Shipping traffic
    Shipping,
    
    /// Biological (marine life)
    Biological,
    
    /// Seismic activity
    Seismic,
    
    /// Industrial activity
    Industrial,
    
    /// Custom noise source
    Custom(String),
}

/// Thermal environment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThermalEnvironment {
    /// Thermal layers in the water column
    pub thermal_layers: Vec<ThermalLayer>,
    
    /// Heat sources
    pub heat_sources: Vec<ThermalSource>,
}

/// Thermal layer
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThermalLayer {
    /// Depth range in meters
    pub depth_range: (f64, f64),
    
    /// Temperature in Celsius
    pub temperature_c: f64,
    
    /// Thermal conductivity
    pub conductivity: f64,
}

/// Thermal source
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThermalSource {
    /// Position of thermal source
    pub position: Position3D,
    
    /// Heat output in watts
    pub heat_output_w: f64,
    
    /// Source type
    pub source_type: ThermalSourceType,
}

/// Types of thermal sources
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ThermalSourceType {
    /// Geothermal vent
    GeothermalVent,
    
    /// Underwater volcano
    Volcano,
    
    /// Industrial discharge
    Industrial,
    
    /// Custom thermal source
    Custom(String),
}

impl Environment {
    /// Create a standard ocean environment
    pub fn standard_ocean() -> Self {
        Self {
            ocean: OceanConditions::standard(),
            weather: WeatherConditions::standard(),
            bathymetry: Bathymetry::deep_ocean(),
            acoustic_environment: AcousticEnvironment::standard(),
            thermal_environment: ThermalEnvironment::standard(),
            current_time: Duration::from_secs(0),
        }
    }
    
    /// Update the environment for the given time step
    pub fn update(&mut self, time_step: Duration) {
        self.current_time += time_step;
        
        // Update dynamic environmental conditions
        // This could include tidal changes, weather updates, etc.
    }
    
    /// Get water temperature at a specific depth
    pub fn get_temperature_at_depth(&self, depth_m: f64) -> f64 {
        for layer in &self.ocean.temperature_profile.layers {
            if depth_m >= layer.depth_range.0 && depth_m <= layer.depth_range.1 {
                let depth_fraction = (depth_m - layer.depth_range.0) / 
                                   (layer.depth_range.1 - layer.depth_range.0);
                return layer.temp_top_c + (layer.temp_bottom_c - layer.temp_top_c) * depth_fraction;
            }
        }
        
        // Default to surface temperature if no layer found
        self.ocean.temperature_profile.surface_temp_c
    }
    
    /// Get salinity at a specific depth
    pub fn get_salinity_at_depth(&self, depth_m: f64) -> f64 {
        for layer in &self.ocean.salinity_profile.layers {
            if depth_m >= layer.depth_range.0 && depth_m <= layer.depth_range.1 {
                let depth_fraction = (depth_m - layer.depth_range.0) / 
                                   (layer.depth_range.1 - layer.depth_range.0);
                return layer.salinity_top_psu + 
                       (layer.salinity_bottom_psu - layer.salinity_top_psu) * depth_fraction;
            }
        }
        
        // Default to surface salinity if no layer found
        self.ocean.salinity_profile.surface_salinity_psu
    }
    
    /// Get water density at a specific depth
    pub fn get_density_at_depth(&self, depth_m: f64) -> f64 {
        for layer in &self.ocean.density_profile.layers {
            if depth_m >= layer.depth_range.0 && depth_m <= layer.depth_range.1 {
                let depth_fraction = (depth_m - layer.depth_range.0) / 
                                   (layer.depth_range.1 - layer.depth_range.0);
                return layer.density_top_kg_m3 + 
                       (layer.density_bottom_kg_m3 - layer.density_top_kg_m3) * depth_fraction;
            }
        }
        
        // Default to surface density if no layer found
        self.ocean.density_profile.surface_density_kg_m3
    }
    
    /// Get seafloor depth at a position
    pub fn get_seafloor_depth(&self, _position: &Position3D) -> f64 {
        // Simplified - return average depth
        // In a real implementation, this would interpolate from bathymetry data
        self.bathymetry.average_depth_m
    }
}

impl OceanConditions {
    /// Standard ocean conditions
    pub fn standard() -> Self {
        Self {
            temperature_profile: TemperatureProfile::standard(),
            salinity_profile: SalinityProfile::standard(),
            currents: vec![
                OceanCurrent {
                    depth_range: (0.0, 100.0),
                    velocity_ms: 0.5,
                    direction_deg: 90.0,
                    current_type: CurrentType::Surface,
                },
            ],
            sea_state: SeaState::calm(),
            density_profile: DensityProfile::standard(),
        }
    }
}

impl TemperatureProfile {
    /// Standard temperature profile
    pub fn standard() -> Self {
        Self {
            surface_temp_c: 15.0,
            layers: vec![
                TemperatureLayer {
                    depth_range: (0.0, 200.0),
                    temp_top_c: 15.0,
                    temp_bottom_c: 10.0,
                    gradient_c_per_m: -0.025,
                },
                TemperatureLayer {
                    depth_range: (200.0, 1000.0),
                    temp_top_c: 10.0,
                    temp_bottom_c: 4.0,
                    gradient_c_per_m: -0.0075,
                },
            ],
            thermocline: Some(Thermocline {
                depth_m: 100.0,
                thickness_m: 50.0,
                temp_change_c: 8.0,
            }),
        }
    }
}

impl SalinityProfile {
    /// Standard salinity profile
    pub fn standard() -> Self {
        Self {
            surface_salinity_psu: 35.0,
            layers: vec![
                SalinityLayer {
                    depth_range: (0.0, 1000.0),
                    salinity_top_psu: 35.0,
                    salinity_bottom_psu: 34.8,
                },
            ],
            halocline: None,
        }
    }
}

impl DensityProfile {
    /// Standard density profile
    pub fn standard() -> Self {
        Self {
            surface_density_kg_m3: 1025.0,
            layers: vec![
                DensityLayer {
                    depth_range: (0.0, 1000.0),
                    density_top_kg_m3: 1025.0,
                    density_bottom_kg_m3: 1028.0,
                },
            ],
        }
    }
}

impl SeaState {
    /// Calm sea conditions
    pub fn calm() -> Self {
        Self {
            sea_state_number: 2,
            significant_wave_height_m: 0.5,
            wave_period_s: 4.0,
            wave_direction_deg: 270.0,
            wind_speed_ms: 5.0,
            wind_direction_deg: 270.0,
        }
    }
}

impl WeatherConditions {
    /// Standard weather conditions
    pub fn standard() -> Self {
        Self {
            air_temperature_c: 15.0,
            pressure_hpa: 1013.25,
            humidity_percent: 70.0,
            visibility_m: 10000.0,
            cloud_cover_percent: 50.0,
            precipitation: None,
        }
    }
}

impl Bathymetry {
    /// Deep ocean bathymetry
    pub fn deep_ocean() -> Self {
        Self {
            average_depth_m: 4000.0,
            maximum_depth_m: 6000.0,
            minimum_depth_m: 2000.0,
            seafloor_type: SeafloorType::Mud,
            contours: Vec::new(),
        }
    }
}

impl AcousticEnvironment {
    /// Standard acoustic environment
    pub fn standard() -> Self {
        Self {
            sound_speed_profile: vec![
                SoundSpeedLayer {
                    depth_range: (0.0, 1000.0),
                    speed_top_ms: 1500.0,
                    speed_bottom_ms: 1480.0,
                },
            ],
            ambient_noise_db: 60.0,
            noise_sources: Vec::new(),
        }
    }
}

impl ThermalEnvironment {
    /// Standard thermal environment
    pub fn standard() -> Self {
        Self {
            thermal_layers: vec![
                ThermalLayer {
                    depth_range: (0.0, 1000.0),
                    temperature_c: 15.0,
                    conductivity: 0.6,
                },
            ],
            heat_sources: Vec::new(),
        }
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self::standard_ocean()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_environment_creation() {
        let env = Environment::standard_ocean();
        assert_eq!(env.ocean.temperature_profile.surface_temp_c, 15.0);
        assert_eq!(env.ocean.salinity_profile.surface_salinity_psu, 35.0);
    }
    
    #[test]
    fn test_temperature_at_depth() {
        let env = Environment::standard_ocean();
        let temp_surface = env.get_temperature_at_depth(0.0);
        let temp_deep = env.get_temperature_at_depth(500.0);
        
        assert_eq!(temp_surface, 15.0);
        assert!(temp_deep < temp_surface);
    }
    
    #[test]
    fn test_salinity_at_depth() {
        let env = Environment::standard_ocean();
        let salinity = env.get_salinity_at_depth(100.0);
        assert!(salinity > 0.0);
    }
    
    #[test]
    fn test_density_at_depth() {
        let env = Environment::standard_ocean();
        let density_surface = env.get_density_at_depth(0.0);
        let density_deep = env.get_density_at_depth(500.0);
        
        assert!(density_deep > density_surface);
    }
}
