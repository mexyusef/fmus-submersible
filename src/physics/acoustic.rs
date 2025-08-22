//! Acoustic propagation models for underwater environments.
//!
//! This module provides models for sound propagation underwater, including
//! sonar detection, acoustic signatures, and environmental effects.

use serde::{Serialize, Deserialize};
use std::f64::consts::PI;

/// Acoustic propagation model
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcousticModel {
    /// Sound speed profile
    pub sound_speed_profile: SoundSpeedProfile,
    
    /// Absorption coefficients
    pub absorption: AbsorptionModel,
    
    /// Scattering model
    pub scattering: ScatteringModel,
    
    /// Ambient noise model
    pub ambient_noise: AmbientNoiseModel,
}

/// Sound speed profile in water
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoundSpeedProfile {
    /// Surface sound speed in m/s
    pub surface_speed_ms: f64,
    
    /// Sound speed gradient with depth
    pub depth_gradient: f64,
    
    /// Temperature effect coefficient
    pub temperature_coefficient: f64,
    
    /// Salinity effect coefficient
    pub salinity_coefficient: f64,
    
    /// Pressure effect coefficient
    pub pressure_coefficient: f64,
}

/// Acoustic absorption model
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AbsorptionModel {
    /// Frequency-dependent absorption coefficients
    pub frequency_coefficients: Vec<FrequencyAbsorption>,
    
    /// Temperature dependence
    pub temperature_dependence: f64,
    
    /// Salinity dependence
    pub salinity_dependence: f64,
}

/// Frequency-specific absorption
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrequencyAbsorption {
    /// Frequency in Hz
    pub frequency_hz: f64,
    
    /// Absorption coefficient in dB/km
    pub absorption_db_per_km: f64,
}

/// Acoustic scattering model
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScatteringModel {
    /// Volume scattering strength
    pub volume_scattering_db: f64,
    
    /// Surface scattering strength
    pub surface_scattering_db: f64,
    
    /// Bottom scattering strength
    pub bottom_scattering_db: f64,
    
    /// Biological scattering
    pub biological_scattering_db: f64,
}

/// Ambient noise model
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AmbientNoiseModel {
    /// Sea state noise level
    pub sea_state_noise_db: f64,
    
    /// Shipping noise level
    pub shipping_noise_db: f64,
    
    /// Biological noise level
    pub biological_noise_db: f64,
    
    /// Thermal noise level
    pub thermal_noise_db: f64,
}

/// Sonar equation parameters
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SonarEquation {
    /// Source level in dB re 1 μPa @ 1m
    pub source_level_db: f64,
    
    /// Target strength in dB
    pub target_strength_db: f64,
    
    /// Noise level in dB
    pub noise_level_db: f64,
    
    /// Detection threshold in dB
    pub detection_threshold_db: f64,
    
    /// Directivity index in dB
    pub directivity_index_db: f64,
}

/// Acoustic signature of a vessel
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcousticSignature {
    /// Radiated noise spectrum
    pub radiated_noise: Vec<FrequencyComponent>,
    
    /// Target strength vs frequency
    pub target_strength: Vec<FrequencyComponent>,
    
    /// Doppler characteristics
    pub doppler: DopplerCharacteristics,
}

/// Frequency component of acoustic signature
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrequencyComponent {
    /// Frequency in Hz
    pub frequency_hz: f64,
    
    /// Amplitude in dB
    pub amplitude_db: f64,
}

/// Doppler effect characteristics
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DopplerCharacteristics {
    /// Doppler shift factor
    pub shift_factor: f64,
    
    /// Bearing rate effect
    pub bearing_rate_effect: f64,
}

impl AcousticModel {
    /// Create a standard ocean acoustic model
    pub fn standard_ocean() -> Self {
        Self {
            sound_speed_profile: SoundSpeedProfile::standard(),
            absorption: AbsorptionModel::standard(),
            scattering: ScatteringModel::standard(),
            ambient_noise: AmbientNoiseModel::standard(),
        }
    }
    
    /// Calculate sound speed at given depth and conditions
    pub fn calculate_sound_speed(&self, depth_m: f64, temperature_c: f64, salinity_psu: f64) -> f64 {
        let pressure_bar = depth_m / 10.0; // Approximate pressure
        
        self.sound_speed_profile.surface_speed_ms +
        self.sound_speed_profile.depth_gradient * depth_m +
        self.sound_speed_profile.temperature_coefficient * temperature_c +
        self.sound_speed_profile.salinity_coefficient * salinity_psu +
        self.sound_speed_profile.pressure_coefficient * pressure_bar
    }
    
    /// Calculate transmission loss
    pub fn calculate_transmission_loss(&self, range_km: f64, frequency_hz: f64, depth_m: f64) -> f64 {
        // Simplified transmission loss calculation
        let spreading_loss = 20.0 * range_km.log10(); // Spherical spreading
        let absorption_loss = self.get_absorption_coefficient(frequency_hz) * range_km;
        let scattering_loss = self.scattering.volume_scattering_db * (range_km / 10.0);
        
        spreading_loss + absorption_loss + scattering_loss
    }
    
    /// Get absorption coefficient for a given frequency
    pub fn get_absorption_coefficient(&self, frequency_hz: f64) -> f64 {
        // Find closest frequency in the absorption model
        self.absorption.frequency_coefficients
            .iter()
            .min_by(|a, b| {
                (a.frequency_hz - frequency_hz).abs()
                    .partial_cmp(&(b.frequency_hz - frequency_hz).abs())
                    .unwrap()
            })
            .map(|f| f.absorption_db_per_km)
            .unwrap_or(0.1) // Default absorption
    }
    
    /// Calculate detection range using sonar equation
    pub fn calculate_detection_range(&self, sonar_eq: &SonarEquation, frequency_hz: f64) -> f64 {
        let figure_of_merit = sonar_eq.source_level_db + 
                             sonar_eq.target_strength_db + 
                             sonar_eq.directivity_index_db -
                             sonar_eq.noise_level_db -
                             sonar_eq.detection_threshold_db;
        
        // Solve for range where transmission loss equals figure of merit
        let absorption_coeff = self.get_absorption_coefficient(frequency_hz);
        
        // Simplified range calculation (assuming spherical spreading + absorption)
        let range_km = (figure_of_merit / (20.0 + absorption_coeff)).exp() / 10.0;
        range_km.max(0.1).min(100.0) // Reasonable bounds
    }
    
    /// Calculate probability of detection
    pub fn calculate_detection_probability(&self, signal_to_noise_ratio_db: f64) -> f64 {
        // Simplified detection probability based on SNR
        if signal_to_noise_ratio_db < 0.0 {
            0.0
        } else if signal_to_noise_ratio_db > 20.0 {
            1.0
        } else {
            signal_to_noise_ratio_db / 20.0
        }
    }
}

impl SoundSpeedProfile {
    /// Standard ocean sound speed profile
    pub fn standard() -> Self {
        Self {
            surface_speed_ms: 1500.0,
            depth_gradient: -0.017, // Typical gradient
            temperature_coefficient: 4.0,
            salinity_coefficient: 1.3,
            pressure_coefficient: 0.016,
        }
    }
}

impl AbsorptionModel {
    /// Standard absorption model
    pub fn standard() -> Self {
        Self {
            frequency_coefficients: vec![
                FrequencyAbsorption { frequency_hz: 100.0, absorption_db_per_km: 0.001 },
                FrequencyAbsorption { frequency_hz: 1000.0, absorption_db_per_km: 0.01 },
                FrequencyAbsorption { frequency_hz: 10000.0, absorption_db_per_km: 0.1 },
                FrequencyAbsorption { frequency_hz: 100000.0, absorption_db_per_km: 1.0 },
            ],
            temperature_dependence: 0.02,
            salinity_dependence: 0.01,
        }
    }
}

impl ScatteringModel {
    /// Standard scattering model
    pub fn standard() -> Self {
        Self {
            volume_scattering_db: -80.0,
            surface_scattering_db: -20.0,
            bottom_scattering_db: -30.0,
            biological_scattering_db: -70.0,
        }
    }
}

impl AmbientNoiseModel {
    /// Standard ambient noise model
    pub fn standard() -> Self {
        Self {
            sea_state_noise_db: 60.0,
            shipping_noise_db: 70.0,
            biological_noise_db: 50.0,
            thermal_noise_db: 40.0,
        }
    }
    
    /// Calculate total ambient noise
    pub fn total_noise_level(&self) -> f64 {
        // Combine noise sources (energy addition)
        let total_energy = 10.0_f64.powf(self.sea_state_noise_db / 10.0) +
                          10.0_f64.powf(self.shipping_noise_db / 10.0) +
                          10.0_f64.powf(self.biological_noise_db / 10.0) +
                          10.0_f64.powf(self.thermal_noise_db / 10.0);
        
        10.0 * total_energy.log10()
    }
}

impl AcousticSignature {
    /// Create a submarine acoustic signature
    pub fn submarine(speed_knots: f64, depth_m: f64) -> Self {
        let base_noise = 120.0 + 20.0 * (speed_knots / 10.0).log10();
        
        Self {
            radiated_noise: vec![
                FrequencyComponent { frequency_hz: 50.0, amplitude_db: base_noise - 10.0 },
                FrequencyComponent { frequency_hz: 100.0, amplitude_db: base_noise },
                FrequencyComponent { frequency_hz: 200.0, amplitude_db: base_noise - 5.0 },
                FrequencyComponent { frequency_hz: 500.0, amplitude_db: base_noise - 15.0 },
            ],
            target_strength: vec![
                FrequencyComponent { frequency_hz: 1000.0, amplitude_db: 15.0 },
                FrequencyComponent { frequency_hz: 5000.0, amplitude_db: 10.0 },
                FrequencyComponent { frequency_hz: 10000.0, amplitude_db: 5.0 },
            ],
            doppler: DopplerCharacteristics {
                shift_factor: speed_knots * 0.514444 / 1500.0, // v/c
                bearing_rate_effect: 1.0,
            },
        }
    }
    
    /// Get radiated noise level at a specific frequency
    pub fn get_radiated_noise(&self, frequency_hz: f64) -> f64 {
        self.radiated_noise
            .iter()
            .min_by(|a, b| {
                (a.frequency_hz - frequency_hz).abs()
                    .partial_cmp(&(b.frequency_hz - frequency_hz).abs())
                    .unwrap()
            })
            .map(|f| f.amplitude_db)
            .unwrap_or(100.0) // Default noise level
    }
    
    /// Get target strength at a specific frequency
    pub fn get_target_strength(&self, frequency_hz: f64) -> f64 {
        self.target_strength
            .iter()
            .min_by(|a, b| {
                (a.frequency_hz - frequency_hz).abs()
                    .partial_cmp(&(b.frequency_hz - frequency_hz).abs())
                    .unwrap()
            })
            .map(|f| f.amplitude_db)
            .unwrap_or(0.0) // Default target strength
    }
}

impl Default for AcousticModel {
    fn default() -> Self {
        Self::standard_ocean()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_sound_speed_calculation() {
        let model = AcousticModel::standard_ocean();
        let speed = model.calculate_sound_speed(100.0, 15.0, 35.0);
        assert!(speed > 1400.0 && speed < 1600.0);
    }
    
    #[test]
    fn test_transmission_loss() {
        let model = AcousticModel::standard_ocean();
        let tl = model.calculate_transmission_loss(10.0, 1000.0, 100.0);
        assert!(tl > 0.0);
    }
    
    #[test]
    fn test_detection_range() {
        let model = AcousticModel::standard_ocean();
        let sonar_eq = SonarEquation {
            source_level_db: 220.0,
            target_strength_db: 10.0,
            noise_level_db: 60.0,
            detection_threshold_db: 10.0,
            directivity_index_db: 15.0,
        };
        
        let range = model.calculate_detection_range(&sonar_eq, 1000.0);
        assert!(range > 0.0);
    }
    
    #[test]
    fn test_acoustic_signature() {
        let signature = AcousticSignature::submarine(15.0, 100.0);
        let noise = signature.get_radiated_noise(100.0);
        let ts = signature.get_target_strength(1000.0);
        
        assert!(noise > 0.0);
        assert!(ts >= 0.0);
    }
    
    #[test]
    fn test_ambient_noise() {
        let noise_model = AmbientNoiseModel::standard();
        let total = noise_model.total_noise_level();
        assert!(total > 0.0);
    }
}
