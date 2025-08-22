//! Buoyancy calculations for underwater vessels.
//!
//! This module provides models for calculating the buoyancy forces
//! acting on underwater vessels.

use serde::{Serialize, Deserialize};
use nalgebra::Vector3;

/// Density of seawater in kg/m^3 at standard conditions
pub const SEAWATER_DENSITY: f64 = 1025.0;

/// Acceleration due to gravity in m/s^2
pub const GRAVITY: f64 = 9.81;

/// Models the buoyancy characteristics of a vessel
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BuoyancyModel {
    /// Vessel displacement in metric tons (mass of water displaced)
    pub displacement_tons: f64,
    
    /// Maximum ballast capacity in metric tons
    pub ballast_capacity_tons: f64,
    
    /// Current ballast level as fraction of capacity (0.0 to 1.0)
    pub ballast_level: f64,
    
    /// Hull volume in cubic meters
    pub hull_volume_m3: f64,
    
    /// Center of buoyancy relative to vessel center (x, y, z) in meters
    pub center_of_buoyancy: Vector3<f64>,
    
    /// Center of gravity relative to vessel center (x, y, z) in meters
    pub center_of_gravity: Vector3<f64>,
    
    /// Water density used for calculations in kg/m^3
    pub water_density: f64,
}

impl BuoyancyModel {
    /// Creates a new buoyancy model from vessel displacement
    pub fn new(displacement_tons: f64, ballast_capacity_tons: f64) -> Self {
        // Approximate hull volume based on displacement
        let hull_volume_m3 = displacement_tons / (SEAWATER_DENSITY / 1000.0);
        
        Self {
            displacement_tons,
            ballast_capacity_tons,
            ballast_level: 0.0,
            hull_volume_m3,
            center_of_buoyancy: Vector3::new(0.0, 0.0, 0.0),
            center_of_gravity: Vector3::new(0.0, 0.0, 0.1), // Slightly below CoB for stability
            water_density: SEAWATER_DENSITY,
        }
    }
    
    /// Calculate the current vessel mass in metric tons, including ballast
    pub fn total_mass_tons(&self) -> f64 {
        self.displacement_tons + (self.ballast_level * self.ballast_capacity_tons)
    }
    
    /// Convert mass from tons to kilograms
    pub fn total_mass_kg(&self) -> f64 {
        self.total_mass_tons() * 1000.0
    }
    
    /// Calculate the current buoyancy force in Newtons
    pub fn buoyancy_force(&self) -> f64 {
        self.hull_volume_m3 * self.water_density * GRAVITY
    }
    
    /// Calculate the current weight force in Newtons
    pub fn weight_force(&self) -> f64 {
        self.total_mass_kg() * GRAVITY
    }
    
    /// Calculate the net vertical force (positive is upward)
    pub fn net_vertical_force(&self) -> f64 {
        self.buoyancy_force() - self.weight_force()
    }
    
    /// Returns true if the vessel is positively buoyant (will float upward)
    pub fn is_positively_buoyant(&self) -> bool {
        self.net_vertical_force() > 0.0
    }
    
    /// Returns true if the vessel is neutrally buoyant (will maintain depth)
    pub fn is_neutrally_buoyant(&self) -> bool {
        self.net_vertical_force().abs() < 100.0  // Allow a small margin of error
    }
    
    /// Returns true if the vessel is negatively buoyant (will sink)
    pub fn is_negatively_buoyant(&self) -> bool {
        self.net_vertical_force() < 0.0
    }
    
    /// Adjust ballast level to achieve neutral buoyancy
    pub fn adjust_for_neutral_buoyancy(&mut self) -> f64 {
        // Simple iteration to find neutral buoyancy
        let mut iterations = 0;
        while !self.is_neutrally_buoyant() && iterations < 100 {
            if self.is_positively_buoyant() {
                self.ballast_level += 0.01;
                if self.ballast_level > 1.0 {
                    self.ballast_level = 1.0;
                    break;
                }
            } else {
                self.ballast_level -= 0.01;
                if self.ballast_level < 0.0 {
                    self.ballast_level = 0.0;
                    break;
                }
            }
            iterations += 1;
        }
        
        self.ballast_level
    }
    
    /// Calculate the vertical acceleration due to buoyancy (m/s^2)
    pub fn vertical_acceleration(&self) -> f64 {
        self.net_vertical_force() / self.total_mass_kg()
    }
    
    /// Calculate the time to surface or reach maximum depth
    pub fn time_to_surface_or_max_depth(&self, current_depth: f64, max_depth: Option<f64>) -> Option<f64> {
        let accel = self.vertical_acceleration();
        
        if accel.abs() < 0.001 {
            return None; // Essentially neutral buoyancy
        }
        
        if accel > 0.0 {
            // Rising
            let time_to_surface = (2.0 * current_depth / accel).sqrt();
            Some(time_to_surface)
        } else {
            // Sinking
            if let Some(max_depth) = max_depth {
                if current_depth < max_depth {
                    let distance_to_max = max_depth - current_depth;
                    let time_to_max = (2.0 * distance_to_max / accel.abs()).sqrt();
                    Some(time_to_max)
                } else {
                    None // Already beyond max depth
                }
            } else {
                None // No max depth specified
            }
        }
    }
    
    /// Calculate buoyancy stability (restoring moment) when tilted
    pub fn stability_moment(&self, tilt_angle_rad: f64) -> f64 {
        // Distance between center of buoyancy and center of gravity
        let cob_cog_distance = (self.center_of_buoyancy - self.center_of_gravity).norm();
        
        // For small angles, the restoring moment is proportional to sin(angle)
        let restoring_moment = self.buoyancy_force() * cob_cog_distance * tilt_angle_rad.sin();
        
        restoring_moment
    }
    
    /// Adjust water density based on depth, temperature, and salinity
    pub fn update_water_density(&mut self, depth: f64, temperature_celsius: f64, salinity_ppt: f64) {
        // Simplified UNESCO equation of state for seawater
        // Base density at surface
        let rho0 = 999.842594 + 6.793952e-2 * temperature_celsius - 9.095290e-3 * temperature_celsius.powi(2) +
                   1.001685e-4 * temperature_celsius.powi(3) - 1.120083e-6 * temperature_celsius.powi(4) +
                   6.536332e-9 * temperature_celsius.powi(5);
        
        // Salinity effect
        let a = 8.24493e-1 - 4.0899e-3 * temperature_celsius + 7.6438e-5 * temperature_celsius.powi(2) -
               8.2467e-7 * temperature_celsius.powi(3) + 5.3875e-9 * temperature_celsius.powi(4);
        
        let b = -5.72466e-3 + 1.0227e-4 * temperature_celsius - 1.6546e-6 * temperature_celsius.powi(2);
        
        let rho_s = rho0 + a * salinity_ppt + b * salinity_ppt.sqrt() * salinity_ppt;
        
        // Depth/pressure effect (simplified)
        let compression = 1.0 + (depth * 4.5e-5); // Approximate compression with depth
        
        self.water_density = rho_s * compression;
    }
}

impl Default for BuoyancyModel {
    fn default() -> Self {
        Self {
            displacement_tons: 1000.0,
            ballast_capacity_tons: 200.0,
            ballast_level: 0.5,
            hull_volume_m3: 1000.0 / (SEAWATER_DENSITY / 1000.0),
            center_of_buoyancy: Vector3::new(0.0, 0.0, 0.0),
            center_of_gravity: Vector3::new(0.0, 0.0, 0.1),
            water_density: SEAWATER_DENSITY,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_buoyancy_model_creation() {
        let model = BuoyancyModel::new(1000.0, 200.0);
        
        // Check that hull volume is calculated correctly
        assert!((model.hull_volume_m3 - 1000.0 / (SEAWATER_DENSITY / 1000.0)).abs() < 0.001);
    }
    
    #[test]
    fn test_buoyancy_calculations() {
        let mut model = BuoyancyModel::new(1000.0, 200.0);
        
        // With no ballast, should be neutrally or positively buoyant
        assert!(model.net_vertical_force() >= 0.0);
        
        // Add some ballast
        model.ballast_level = 0.5;
        
        // Recalculate forces
        let buoyancy = model.buoyancy_force();
        let weight = model.weight_force();
        let net_force = model.net_vertical_force();
        
        // Net force should be the difference
        assert!((net_force - (buoyancy - weight)).abs() < 0.001);
    }
    
    #[test]
    fn test_neutral_buoyancy_adjustment() {
        let mut model = BuoyancyModel::new(1000.0, 200.0);
        
        // Start with empty ballast
        model.ballast_level = 0.0;
        
        // Should be positively buoyant
        assert!(model.is_positively_buoyant());
        
        // Adjust for neutral buoyancy
        model.adjust_for_neutral_buoyancy();
        
        // Should now be neutrally buoyant
        assert!(model.is_neutrally_buoyant());
    }
    
    #[test]
    fn test_water_density_update() {
        let mut model = BuoyancyModel::default();
        
        // Get initial density
        let initial_density = model.water_density;
        
        // Update for deep, cold, high-salinity water
        model.update_water_density(1000.0, 4.0, 35.0);
        
        // Density should increase
        assert!(model.water_density > initial_density);
        
        // Update for warm, low-salinity surface water
        model.update_water_density(0.0, 25.0, 20.0);
        
        // Density should decrease
        assert!(model.water_density < initial_density);
    }
} 