//! Stability calculations for underwater vessels.
//!
//! This module provides models for vessel stability, including metacentric height,
//! righting moments, and stability criteria.

use serde::{Serialize, Deserialize};
use nalgebra::Vector3;

/// Stability model for underwater vessels
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StabilityModel {
    /// Metacentric height in meters
    pub metacentric_height_m: f64,
    
    /// Center of gravity position
    pub center_of_gravity: Vector3<f64>,
    
    /// Center of buoyancy position
    pub center_of_buoyancy: Vector3<f64>,
    
    /// Moment of inertia about different axes
    pub moments_of_inertia: MomentsOfInertia,
    
    /// Stability margins
    pub stability_margins: StabilityMargins,
}

/// Moments of inertia about different axes
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MomentsOfInertia {
    /// Moment of inertia about x-axis (roll)
    pub ixx: f64,
    
    /// Moment of inertia about y-axis (pitch)
    pub iyy: f64,
    
    /// Moment of inertia about z-axis (yaw)
    pub izz: f64,
    
    /// Product of inertia xy
    pub ixy: f64,
    
    /// Product of inertia xz
    pub ixz: f64,
    
    /// Product of inertia yz
    pub iyz: f64,
}

/// Stability margins and criteria
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StabilityMargins {
    /// Roll stability margin in degrees
    pub roll_margin_deg: f64,
    
    /// Pitch stability margin in degrees
    pub pitch_margin_deg: f64,
    
    /// Maximum allowable heel angle in degrees
    pub max_heel_angle_deg: f64,
    
    /// Righting arm curve parameters
    pub righting_arm: RightingArmCurve,
}

/// Righting arm curve characteristics
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RightingArmCurve {
    /// Maximum righting arm in meters
    pub max_righting_arm_m: f64,
    
    /// Angle of maximum righting arm in degrees
    pub angle_of_max_arm_deg: f64,
    
    /// Range of positive stability in degrees
    pub positive_range_deg: f64,
    
    /// Area under the curve (stability index)
    pub area_under_curve: f64,
}

/// Stability condition of the vessel
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StabilityCondition {
    /// Vessel is stable
    Stable,
    
    /// Vessel is marginally stable
    MarginallyStable,
    
    /// Vessel is unstable
    Unstable,
    
    /// Vessel is in critical condition
    Critical,
}

impl StabilityModel {
    /// Create a submarine stability model
    pub fn submarine(length_m: f64, beam_m: f64, displacement_tons: f64) -> Self {
        let mass_kg = displacement_tons * 1000.0;
        
        Self {
            metacentric_height_m: 0.5, // Typical submarine GM
            center_of_gravity: Vector3::new(0.0, 0.0, -2.0),
            center_of_buoyancy: Vector3::new(0.0, 0.0, -1.5),
            moments_of_inertia: MomentsOfInertia::submarine(length_m, beam_m, mass_kg),
            stability_margins: StabilityMargins::submarine(),
        }
    }
    
    /// Create a surface ship stability model
    pub fn surface_ship(length_m: f64, beam_m: f64, displacement_tons: f64) -> Self {
        let mass_kg = displacement_tons * 1000.0;
        
        Self {
            metacentric_height_m: 1.5, // Typical surface ship GM
            center_of_gravity: Vector3::new(0.0, 0.0, 5.0),
            center_of_buoyancy: Vector3::new(0.0, 0.0, 2.0),
            moments_of_inertia: MomentsOfInertia::surface_ship(length_m, beam_m, mass_kg),
            stability_margins: StabilityMargins::surface_ship(),
        }
    }
    
    /// Calculate righting moment for a given heel angle
    pub fn calculate_righting_moment(&self, heel_angle_rad: f64) -> f64 {
        let displacement_weight = 9.81 * 1000.0; // Simplified weight calculation
        displacement_weight * self.metacentric_height_m * heel_angle_rad.sin()
    }
    
    /// Calculate righting arm for a given heel angle
    pub fn calculate_righting_arm(&self, heel_angle_rad: f64) -> f64 {
        self.metacentric_height_m * heel_angle_rad.sin()
    }
    
    /// Assess overall stability condition
    pub fn assess_stability(&self, current_heel_deg: f64, current_trim_deg: f64) -> StabilityCondition {
        let heel_rad = current_heel_deg.to_radians();
        let trim_rad = current_trim_deg.to_radians();
        
        // Check metacentric height
        if self.metacentric_height_m < 0.0 {
            return StabilityCondition::Unstable;
        }
        
        // Check heel angle
        if current_heel_deg.abs() > self.stability_margins.max_heel_angle_deg {
            return StabilityCondition::Critical;
        }
        
        // Check righting moment
        let righting_moment = self.calculate_righting_moment(heel_rad);
        if righting_moment < 0.0 {
            return StabilityCondition::Unstable;
        }
        
        // Check stability margins
        if current_heel_deg.abs() > self.stability_margins.roll_margin_deg * 0.8 ||
           current_trim_deg.abs() > self.stability_margins.pitch_margin_deg * 0.8 {
            return StabilityCondition::MarginallyStable;
        }
        
        StabilityCondition::Stable
    }
    
    /// Calculate natural roll period
    pub fn calculate_roll_period(&self, beam_m: f64) -> f64 {
        // Simplified roll period calculation
        let radius_of_gyration = beam_m * 0.35; // Typical value
        2.0 * std::f64::consts::PI * (radius_of_gyration / (9.81 * self.metacentric_height_m)).sqrt()
    }
    
    /// Calculate natural pitch period
    pub fn calculate_pitch_period(&self, length_m: f64) -> f64 {
        // Simplified pitch period calculation
        let radius_of_gyration = length_m * 0.25; // Typical value
        2.0 * std::f64::consts::PI * (radius_of_gyration / (9.81 * self.metacentric_height_m)).sqrt()
    }
    
    /// Check if vessel meets stability criteria
    pub fn meets_stability_criteria(&self) -> bool {
        // Basic stability criteria checks
        self.metacentric_height_m > 0.15 && // Minimum GM
        self.stability_margins.righting_arm.max_righting_arm_m > 0.2 && // Minimum righting arm
        self.stability_margins.righting_arm.positive_range_deg > 30.0 && // Minimum range
        self.stability_margins.righting_arm.area_under_curve > 0.055 // Minimum area
    }
}

impl MomentsOfInertia {
    /// Calculate moments of inertia for a submarine
    pub fn submarine(length_m: f64, beam_m: f64, mass_kg: f64) -> Self {
        Self {
            ixx: mass_kg * beam_m.powi(2) / 12.0,
            iyy: mass_kg * length_m.powi(2) / 12.0,
            izz: mass_kg * (length_m.powi(2) + beam_m.powi(2)) / 12.0,
            ixy: 0.0,
            ixz: 0.0,
            iyz: 0.0,
        }
    }
    
    /// Calculate moments of inertia for a surface ship
    pub fn surface_ship(length_m: f64, beam_m: f64, mass_kg: f64) -> Self {
        Self {
            ixx: mass_kg * beam_m.powi(2) / 10.0, // Slightly different for surface ships
            iyy: mass_kg * length_m.powi(2) / 10.0,
            izz: mass_kg * (length_m.powi(2) + beam_m.powi(2)) / 10.0,
            ixy: 0.0,
            ixz: 0.0,
            iyz: 0.0,
        }
    }
}

impl StabilityMargins {
    /// Typical stability margins for submarines
    pub fn submarine() -> Self {
        Self {
            roll_margin_deg: 15.0,
            pitch_margin_deg: 10.0,
            max_heel_angle_deg: 30.0,
            righting_arm: RightingArmCurve {
                max_righting_arm_m: 0.3,
                angle_of_max_arm_deg: 25.0,
                positive_range_deg: 45.0,
                area_under_curve: 0.08,
            },
        }
    }
    
    /// Typical stability margins for surface ships
    pub fn surface_ship() -> Self {
        Self {
            roll_margin_deg: 25.0,
            pitch_margin_deg: 15.0,
            max_heel_angle_deg: 45.0,
            righting_arm: RightingArmCurve {
                max_righting_arm_m: 0.8,
                angle_of_max_arm_deg: 35.0,
                positive_range_deg: 70.0,
                area_under_curve: 0.15,
            },
        }
    }
}

impl Default for StabilityModel {
    fn default() -> Self {
        Self::submarine(100.0, 10.0, 5000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_submarine_stability() {
        let model = StabilityModel::submarine(100.0, 10.0, 5000.0);
        assert!(model.metacentric_height_m > 0.0);
        assert_eq!(model.assess_stability(0.0, 0.0), StabilityCondition::Stable);
    }
    
    #[test]
    fn test_righting_moment() {
        let model = StabilityModel::submarine(100.0, 10.0, 5000.0);
        let heel_angle = 10.0_f64.to_radians();
        let moment = model.calculate_righting_moment(heel_angle);
        assert!(moment > 0.0);
    }
    
    #[test]
    fn test_stability_assessment() {
        let model = StabilityModel::submarine(100.0, 10.0, 5000.0);
        
        // Test stable condition
        assert_eq!(model.assess_stability(5.0, 2.0), StabilityCondition::Stable);
        
        // Test marginal condition
        assert_eq!(model.assess_stability(12.0, 8.0), StabilityCondition::MarginallyStable);
        
        // Test critical condition
        assert_eq!(model.assess_stability(35.0, 5.0), StabilityCondition::Critical);
    }
    
    #[test]
    fn test_roll_period() {
        let model = StabilityModel::submarine(100.0, 10.0, 5000.0);
        let period = model.calculate_roll_period(10.0);
        assert!(period > 0.0);
        assert!(period < 30.0); // Reasonable roll period
    }
    
    #[test]
    fn test_stability_criteria() {
        let model = StabilityModel::surface_ship(150.0, 20.0, 8000.0);
        assert!(model.meets_stability_criteria());
    }
}
