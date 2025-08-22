//! Hull systems and structural components for underwater vessels.
//!
//! This module defines the hull structure, materials, and acoustic properties
//! that affect vessel stealth and survivability.

use serde::{Serialize, Deserialize};
use strum_macros::{Display, EnumString};

/// Hull system for a vessel
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hull {
    /// Type of hull construction
    pub hull_type: HullType,
    
    /// Primary hull material
    pub material: HullMaterial,
    
    /// Hull thickness in millimeters
    pub thickness_mm: f64,
    
    /// Whether the vessel has a double hull
    pub double_hull: bool,
    
    /// Maximum pressure rating in atmospheres
    pub pressure_rating_atm: f64,
    
    /// Acoustic signature characteristics
    pub acoustic_signature: AcousticSignature,
    
    /// Anechoic coating (if present)
    pub anechoic_coating: Option<AnechoicCoating>,
    
    /// Hull sections
    pub sections: Vec<HullSection>,
    
    /// Current hull integrity (0.0 to 1.0)
    pub integrity: f64,
}

/// Types of hull construction
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum HullType {
    /// Single hull design
    SingleHull,
    
    /// Double hull design
    DoubleHull,
    
    /// Pressure hull only
    PressureHull,
    
    /// Light hull over pressure hull
    LightHull,
    
    /// Composite construction
    Composite,
    
    /// Custom hull type
    Custom(String),
}

/// Hull materials
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum HullMaterial {
    /// High-tensile steel
    HighTensileSteel,
    
    /// Titanium alloy
    TitaniumAlloy,
    
    /// Aluminum alloy
    AluminumAlloy,
    
    /// Carbon fiber composite
    CarbonFiber,
    
    /// Kevlar composite
    Kevlar,
    
    /// Custom material
    Custom(String),
}

/// Acoustic signature characteristics
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AcousticSignature {
    /// Radiated noise level in decibels
    pub radiated_noise_db: f64,
    
    /// Frequency spectrum of noise
    pub frequency_spectrum: Vec<FrequencyComponent>,
    
    /// Reflection characteristics
    pub reflection_coefficient: f64,
    
    /// Absorption characteristics
    pub absorption_coefficient: f64,
}

/// Frequency component of acoustic signature
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrequencyComponent {
    /// Frequency in Hz
    pub frequency_hz: f64,
    
    /// Amplitude in decibels
    pub amplitude_db: f64,
}

/// Anechoic coating properties
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnechoicCoating {
    /// Type of coating
    pub coating_type: CoatingType,
    
    /// Thickness in millimeters
    pub thickness_mm: f64,
    
    /// Frequency range of effectiveness
    pub effective_frequency_range: FrequencyRange,
    
    /// Absorption effectiveness (0.0 to 1.0)
    pub absorption_effectiveness: f64,
    
    /// Current condition (0.0 to 1.0)
    pub condition: f64,
}

/// Types of anechoic coating
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum CoatingType {
    /// Rubber-based coating
    Rubber,
    
    /// Polymer-based coating
    Polymer,
    
    /// Metamaterial coating
    Metamaterial,
    
    /// Composite coating
    Composite,
    
    /// Custom coating type
    Custom(String),
}

/// Frequency range specification
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrequencyRange {
    /// Minimum frequency in Hz
    pub min_hz: f64,
    
    /// Maximum frequency in Hz
    pub max_hz: f64,
}

/// Hull section definition
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HullSection {
    /// Section name
    pub name: String,
    
    /// Section type
    pub section_type: SectionType,
    
    /// Length in meters
    pub length_m: f64,
    
    /// Internal volume in cubic meters
    pub volume_m3: f64,
    
    /// Current integrity (0.0 to 1.0)
    pub integrity: f64,
    
    /// Watertight status
    pub watertight: bool,
}

/// Types of hull sections
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum SectionType {
    /// Forward torpedo room
    ForwardTorpedoRoom,
    
    /// Command and control
    CommandControl,
    
    /// Crew quarters
    CrewQuarters,
    
    /// Engine room
    EngineRoom,
    
    /// Reactor compartment
    ReactorCompartment,
    
    /// Ballast tank
    BallastTank,
    
    /// Storage compartment
    Storage,
    
    /// Custom section type
    Custom(String),
}

impl Hull {
    /// Create a new steel hull
    pub fn steel_hull(thickness_mm: f64, pressure_rating_atm: f64) -> Self {
        Self {
            hull_type: HullType::SingleHull,
            material: HullMaterial::HighTensileSteel,
            thickness_mm,
            double_hull: false,
            pressure_rating_atm,
            acoustic_signature: AcousticSignature::default(),
            anechoic_coating: None,
            sections: Vec::new(),
            integrity: 1.0,
        }
    }
    
    /// Create a new titanium hull
    pub fn titanium_hull(thickness_mm: f64, pressure_rating_atm: f64) -> Self {
        Self {
            hull_type: HullType::SingleHull,
            material: HullMaterial::TitaniumAlloy,
            thickness_mm,
            double_hull: false,
            pressure_rating_atm,
            acoustic_signature: AcousticSignature::default(),
            anechoic_coating: None,
            sections: Vec::new(),
            integrity: 1.0,
        }
    }
    
    /// Add anechoic coating to the hull
    pub fn add_anechoic_coating(&mut self, coating: AnechoicCoating) {
        self.anechoic_coating = Some(coating);
    }
    
    /// Calculate maximum safe depth based on pressure rating
    pub fn max_safe_depth_m(&self) -> f64 {
        // 1 atmosphere = ~10 meters of water depth
        (self.pressure_rating_atm - 1.0) * 10.0
    }
    
    /// Calculate crush depth (typically 1.5x safe depth)
    pub fn crush_depth_m(&self) -> f64 {
        self.max_safe_depth_m() * 1.5
    }
    
    /// Get effective acoustic signature considering coating
    pub fn effective_acoustic_signature(&self) -> AcousticSignature {
        let mut signature = self.acoustic_signature.clone();
        
        if let Some(coating) = &self.anechoic_coating {
            // Reduce radiated noise based on coating effectiveness
            signature.radiated_noise_db -= coating.absorption_effectiveness * 10.0;
            signature.absorption_coefficient += coating.absorption_effectiveness * 0.3;
        }
        
        signature
    }
    
    /// Check if hull can withstand given pressure
    pub fn can_withstand_pressure(&self, pressure_atm: f64) -> bool {
        pressure_atm <= self.pressure_rating_atm && self.integrity > 0.5
    }
    
    /// Add a hull section
    pub fn add_section(&mut self, section: HullSection) {
        self.sections.push(section);
    }
    
    /// Get total internal volume
    pub fn total_volume_m3(&self) -> f64 {
        self.sections.iter().map(|s| s.volume_m3).sum()
    }
}

impl Default for Hull {
    fn default() -> Self {
        Self::steel_hull(50.0, 30.0) // 50mm steel, 30 atm rating
    }
}

impl Default for AcousticSignature {
    fn default() -> Self {
        Self {
            radiated_noise_db: 120.0, // Typical submarine noise level
            frequency_spectrum: vec![
                FrequencyComponent { frequency_hz: 50.0, amplitude_db: 110.0 },
                FrequencyComponent { frequency_hz: 100.0, amplitude_db: 115.0 },
                FrequencyComponent { frequency_hz: 200.0, amplitude_db: 120.0 },
            ],
            reflection_coefficient: 0.8,
            absorption_coefficient: 0.1,
        }
    }
}

impl AnechoicCoating {
    /// Create a standard rubber coating
    pub fn rubber_coating(thickness_mm: f64) -> Self {
        Self {
            coating_type: CoatingType::Rubber,
            thickness_mm,
            effective_frequency_range: FrequencyRange {
                min_hz: 100.0,
                max_hz: 10000.0,
            },
            absorption_effectiveness: 0.7,
            condition: 1.0,
        }
    }
    
    /// Create an advanced metamaterial coating
    pub fn metamaterial_coating(thickness_mm: f64) -> Self {
        Self {
            coating_type: CoatingType::Metamaterial,
            thickness_mm,
            effective_frequency_range: FrequencyRange {
                min_hz: 50.0,
                max_hz: 20000.0,
            },
            absorption_effectiveness: 0.9,
            condition: 1.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_hull_creation() {
        let hull = Hull::steel_hull(40.0, 25.0);
        assert_eq!(hull.thickness_mm, 40.0);
        assert_eq!(hull.pressure_rating_atm, 25.0);
        assert_eq!(hull.material, HullMaterial::HighTensileSteel);
    }
    
    #[test]
    fn test_depth_calculations() {
        let hull = Hull::steel_hull(50.0, 30.0);
        assert_eq!(hull.max_safe_depth_m(), 290.0);
        assert_eq!(hull.crush_depth_m(), 435.0);
    }
    
    #[test]
    fn test_anechoic_coating() {
        let mut hull = Hull::steel_hull(40.0, 25.0);
        let coating = AnechoicCoating::rubber_coating(20.0);
        hull.add_anechoic_coating(coating);
        
        assert!(hull.anechoic_coating.is_some());
        
        let effective_sig = hull.effective_acoustic_signature();
        assert!(effective_sig.radiated_noise_db < hull.acoustic_signature.radiated_noise_db);
    }
}
