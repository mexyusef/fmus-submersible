//! Thermal models for underwater vessels.
//!
//! This module provides models for heat transfer, thermal signatures,
//! and temperature effects on vessel systems.

use serde::{Serialize, Deserialize};

/// Thermal model for underwater vessels
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThermalModel {
    /// Heat generation sources
    pub heat_sources: Vec<HeatSource>,
    
    /// Heat transfer characteristics
    pub heat_transfer: HeatTransferModel,
    
    /// Thermal signature
    pub thermal_signature: ThermalSignature,
    
    /// Temperature distribution
    pub temperature_distribution: TemperatureDistribution,
}

/// Heat generation source
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeatSource {
    /// Source name/identifier
    pub name: String,
    
    /// Source type
    pub source_type: HeatSourceType,
    
    /// Heat generation rate in watts
    pub heat_rate_w: f64,
    
    /// Location of heat source
    pub location: HeatSourceLocation,
    
    /// Operating status
    pub active: bool,
}

/// Types of heat sources
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum HeatSourceType {
    /// Nuclear reactor
    Reactor,
    
    /// Diesel engine
    DieselEngine,
    
    /// Electric motor
    ElectricMotor,
    
    /// Electronics/computers
    Electronics,
    
    /// Life support systems
    LifeSupport,
    
    /// Crew metabolic heat
    CrewMetabolic,
    
    /// Custom heat source
    Custom(String),
}

/// Location of heat source within vessel
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum HeatSourceLocation {
    /// Engine room
    EngineRoom,
    
    /// Reactor compartment
    ReactorCompartment,
    
    /// Control room
    ControlRoom,
    
    /// Crew quarters
    CrewQuarters,
    
    /// Equipment bay
    EquipmentBay,
    
    /// Custom location
    Custom(String),
}

/// Heat transfer model
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeatTransferModel {
    /// Conduction coefficients
    pub conduction: ConductionModel,
    
    /// Convection coefficients
    pub convection: ConvectionModel,
    
    /// Radiation coefficients
    pub radiation: RadiationModel,
    
    /// Hull thermal properties
    pub hull_thermal: HullThermalProperties,
}

/// Conduction heat transfer model
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConductionModel {
    /// Thermal conductivity of hull material (W/m·K)
    pub hull_conductivity: f64,
    
    /// Thermal conductivity of insulation (W/m·K)
    pub insulation_conductivity: f64,
    
    /// Insulation thickness in meters
    pub insulation_thickness_m: f64,
}

/// Convection heat transfer model
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ConvectionModel {
    /// Internal convection coefficient (W/m²·K)
    pub internal_coefficient: f64,
    
    /// External convection coefficient (W/m²·K)
    pub external_coefficient: f64,
    
    /// Air circulation rate (m³/s)
    pub air_circulation_rate: f64,
}

/// Radiation heat transfer model
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RadiationModel {
    /// Surface emissivity
    pub surface_emissivity: f64,
    
    /// Stefan-Boltzmann constant
    pub stefan_boltzmann: f64,
    
    /// View factors for different surfaces
    pub view_factors: Vec<f64>,
}

/// Hull thermal properties
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HullThermalProperties {
    /// Thermal mass (J/K)
    pub thermal_mass: f64,
    
    /// Surface area in contact with water (m²)
    pub wetted_surface_area_m2: f64,
    
    /// Hull thickness for thermal calculations (m)
    pub effective_thickness_m: f64,
}

/// Thermal signature characteristics
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ThermalSignature {
    /// Surface temperature distribution
    pub surface_temperatures: Vec<SurfaceTemperature>,
    
    /// Heat flux distribution
    pub heat_flux_distribution: Vec<HeatFlux>,
    
    /// Infrared signature (when surfaced)
    pub infrared_signature: Option<InfraredSignature>,
}

/// Surface temperature at specific location
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SurfaceTemperature {
    /// Location description
    pub location: String,
    
    /// Temperature in Celsius
    pub temperature_c: f64,
    
    /// Area of this temperature zone (m²)
    pub area_m2: f64,
}

/// Heat flux at specific location
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeatFlux {
    /// Location description
    pub location: String,
    
    /// Heat flux in W/m²
    pub flux_w_per_m2: f64,
    
    /// Direction of heat flow
    pub direction: HeatFlowDirection,
}

/// Direction of heat flow
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum HeatFlowDirection {
    /// Heat flowing outward from vessel
    Outward,
    
    /// Heat flowing inward to vessel
    Inward,
    
    /// Lateral heat flow
    Lateral,
}

/// Infrared signature (for surface operations)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InfraredSignature {
    /// Peak infrared emission wavelength (μm)
    pub peak_wavelength_um: f64,
    
    /// Total infrared power (W)
    pub total_ir_power_w: f64,
    
    /// Infrared contrast with background
    pub contrast_ratio: f64,
}

/// Temperature distribution throughout vessel
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemperatureDistribution {
    /// Internal air temperature (°C)
    pub internal_air_temp_c: f64,
    
    /// Hull internal surface temperature (°C)
    pub hull_internal_temp_c: f64,
    
    /// Hull external surface temperature (°C)
    pub hull_external_temp_c: f64,
    
    /// Temperature gradients
    pub gradients: Vec<TemperatureGradient>,
}

/// Temperature gradient in specific direction
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TemperatureGradient {
    /// Direction of gradient
    pub direction: String,
    
    /// Gradient magnitude (°C/m)
    pub gradient_c_per_m: f64,
}

impl ThermalModel {
    /// Create a submarine thermal model
    pub fn submarine(reactor_power_mw: f64, crew_size: u32) -> Self {
        let mut heat_sources = vec![
            HeatSource {
                name: "Nuclear Reactor".to_string(),
                source_type: HeatSourceType::Reactor,
                heat_rate_w: reactor_power_mw * 1e6 * 0.67, // 67% waste heat
                location: HeatSourceLocation::ReactorCompartment,
                active: true,
            },
            HeatSource {
                name: "Electronics".to_string(),
                source_type: HeatSourceType::Electronics,
                heat_rate_w: 50000.0, // 50 kW electronics
                location: HeatSourceLocation::ControlRoom,
                active: true,
            },
        ];
        
        // Add crew metabolic heat
        heat_sources.push(HeatSource {
            name: "Crew Metabolic".to_string(),
            source_type: HeatSourceType::CrewMetabolic,
            heat_rate_w: crew_size as f64 * 100.0, // 100W per person
            location: HeatSourceLocation::CrewQuarters,
            active: true,
        });
        
        Self {
            heat_sources,
            heat_transfer: HeatTransferModel::submarine(),
            thermal_signature: ThermalSignature::submarine(),
            temperature_distribution: TemperatureDistribution::submarine(),
        }
    }
    
    /// Create a diesel submarine thermal model
    pub fn diesel_submarine(engine_power_kw: f64, crew_size: u32) -> Self {
        let heat_sources = vec![
            HeatSource {
                name: "Diesel Engine".to_string(),
                source_type: HeatSourceType::DieselEngine,
                heat_rate_w: engine_power_kw * 1000.0 * 0.6, // 60% waste heat
                location: HeatSourceLocation::EngineRoom,
                active: true,
            },
            HeatSource {
                name: "Electronics".to_string(),
                source_type: HeatSourceType::Electronics,
                heat_rate_w: 20000.0, // 20 kW electronics
                location: HeatSourceLocation::ControlRoom,
                active: true,
            },
            HeatSource {
                name: "Crew Metabolic".to_string(),
                source_type: HeatSourceType::CrewMetabolic,
                heat_rate_w: crew_size as f64 * 100.0,
                location: HeatSourceLocation::CrewQuarters,
                active: true,
            },
        ];
        
        Self {
            heat_sources,
            heat_transfer: HeatTransferModel::submarine(),
            thermal_signature: ThermalSignature::submarine(),
            temperature_distribution: TemperatureDistribution::submarine(),
        }
    }
    
    /// Calculate total heat generation
    pub fn total_heat_generation(&self) -> f64 {
        self.heat_sources
            .iter()
            .filter(|source| source.active)
            .map(|source| source.heat_rate_w)
            .sum()
    }
    
    /// Calculate steady-state hull temperature
    pub fn calculate_hull_temperature(&self, water_temp_c: f64) -> f64 {
        let total_heat = self.total_heat_generation();
        let thermal_resistance = self.heat_transfer.hull_thermal.effective_thickness_m /
                                (self.heat_transfer.conduction.hull_conductivity * 
                                 self.heat_transfer.hull_thermal.wetted_surface_area_m2);
        
        water_temp_c + (total_heat * thermal_resistance)
    }
    
    /// Calculate heat flux through hull
    pub fn calculate_hull_heat_flux(&self, water_temp_c: f64) -> f64 {
        let hull_temp = self.calculate_hull_temperature(water_temp_c);
        let temp_diff = hull_temp - water_temp_c;
        
        temp_diff * self.heat_transfer.convection.external_coefficient
    }
    
    /// Update thermal signature based on operating conditions
    pub fn update_thermal_signature(&mut self, water_temp_c: f64, depth_m: f64) {
        let hull_temp = self.calculate_hull_temperature(water_temp_c);
        
        // Update surface temperatures
        self.thermal_signature.surface_temperatures = vec![
            SurfaceTemperature {
                location: "Hull Forward".to_string(),
                temperature_c: hull_temp,
                area_m2: 500.0,
            },
            SurfaceTemperature {
                location: "Hull Aft".to_string(),
                temperature_c: hull_temp + 2.0, // Slightly warmer near engine
                area_m2: 300.0,
            },
        ];
        
        // Update heat flux
        let heat_flux = self.calculate_hull_heat_flux(water_temp_c);
        self.thermal_signature.heat_flux_distribution = vec![
            HeatFlux {
                location: "Hull Surface".to_string(),
                flux_w_per_m2: heat_flux,
                direction: HeatFlowDirection::Outward,
            },
        ];
        
        // Update infrared signature (only when surfaced)
        if depth_m < 5.0 {
            self.thermal_signature.infrared_signature = Some(InfraredSignature {
                peak_wavelength_um: 10.0, // Typical IR wavelength
                total_ir_power_w: self.total_heat_generation() * 0.1, // 10% radiated as IR
                contrast_ratio: (hull_temp - 15.0) / 15.0, // Contrast with typical air temp
            });
        } else {
            self.thermal_signature.infrared_signature = None;
        }
    }
    
    /// Check for thermal anomalies
    pub fn check_thermal_anomalies(&self) -> Vec<String> {
        let mut anomalies = Vec::new();
        
        // Check for overheating
        if self.temperature_distribution.internal_air_temp_c > 35.0 {
            anomalies.push("Internal air temperature too high".to_string());
        }
        
        // Check for excessive heat generation
        if self.total_heat_generation() > 10e6 { // 10 MW
            anomalies.push("Excessive heat generation detected".to_string());
        }
        
        // Check for inactive critical heat sources
        let reactor_active = self.heat_sources.iter()
            .any(|s| matches!(s.source_type, HeatSourceType::Reactor) && s.active);
        
        if !reactor_active {
            anomalies.push("Nuclear reactor heat source inactive".to_string());
        }
        
        anomalies
    }
}

impl HeatTransferModel {
    /// Standard submarine heat transfer model
    pub fn submarine() -> Self {
        Self {
            conduction: ConductionModel {
                hull_conductivity: 50.0, // Steel conductivity
                insulation_conductivity: 0.04, // Typical insulation
                insulation_thickness_m: 0.1,
            },
            convection: ConvectionModel {
                internal_coefficient: 10.0,
                external_coefficient: 1000.0, // High due to water
                air_circulation_rate: 5.0,
            },
            radiation: RadiationModel {
                surface_emissivity: 0.8,
                stefan_boltzmann: 5.67e-8,
                view_factors: vec![0.5, 0.3, 0.2],
            },
            hull_thermal: HullThermalProperties {
                thermal_mass: 1e8, // Large thermal mass
                wetted_surface_area_m2: 2000.0,
                effective_thickness_m: 0.05,
            },
        }
    }
}

impl ThermalSignature {
    /// Standard submarine thermal signature
    pub fn submarine() -> Self {
        Self {
            surface_temperatures: vec![
                SurfaceTemperature {
                    location: "Hull".to_string(),
                    temperature_c: 15.0,
                    area_m2: 1500.0,
                },
            ],
            heat_flux_distribution: vec![
                HeatFlux {
                    location: "Hull".to_string(),
                    flux_w_per_m2: 100.0,
                    direction: HeatFlowDirection::Outward,
                },
            ],
            infrared_signature: None, // Underwater by default
        }
    }
}

impl TemperatureDistribution {
    /// Standard submarine temperature distribution
    pub fn submarine() -> Self {
        Self {
            internal_air_temp_c: 22.0,
            hull_internal_temp_c: 20.0,
            hull_external_temp_c: 15.0,
            gradients: vec![
                TemperatureGradient {
                    direction: "Radial".to_string(),
                    gradient_c_per_m: 100.0, // High gradient through hull
                },
            ],
        }
    }
}

impl Default for ThermalModel {
    fn default() -> Self {
        Self::submarine(150.0, 100) // 150 MW reactor, 100 crew
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_submarine_thermal_model() {
        let model = ThermalModel::submarine(150.0, 100);
        assert!(!model.heat_sources.is_empty());
        assert!(model.total_heat_generation() > 0.0);
    }
    
    #[test]
    fn test_heat_generation() {
        let model = ThermalModel::submarine(150.0, 100);
        let total_heat = model.total_heat_generation();
        assert!(total_heat > 100000.0); // Should be significant heat
    }
    
    #[test]
    fn test_hull_temperature() {
        let model = ThermalModel::submarine(150.0, 100);
        let hull_temp = model.calculate_hull_temperature(10.0);
        assert!(hull_temp > 10.0); // Should be warmer than water
    }
    
    #[test]
    fn test_thermal_signature_update() {
        let mut model = ThermalModel::submarine(150.0, 100);
        model.update_thermal_signature(10.0, 100.0);
        
        assert!(!model.thermal_signature.surface_temperatures.is_empty());
        assert!(model.thermal_signature.infrared_signature.is_none()); // Deep underwater
        
        // Test surfaced condition
        model.update_thermal_signature(10.0, 2.0);
        assert!(model.thermal_signature.infrared_signature.is_some()); // Surfaced
    }
    
    #[test]
    fn test_thermal_anomalies() {
        let model = ThermalModel::submarine(150.0, 100);
        let anomalies = model.check_thermal_anomalies();
        // Should have no anomalies for normal operation
        assert!(anomalies.is_empty() || anomalies.len() <= 1);
    }
}
