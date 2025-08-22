//! Hydrodynamics calculations for underwater vessels.
//!
//! This module provides models for fluid dynamics affecting underwater vessels,
//! including drag, lift, and flow characteristics.

use serde::{Serialize, Deserialize};
use nalgebra::Vector3;
use crate::physics::{Position3D, Velocity3D};

/// Hydrodynamics model for underwater vessels
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HydrodynamicsModel {
    /// Drag coefficient
    pub drag_coefficient: f64,
    
    /// Lift coefficient
    pub lift_coefficient: f64,
    
    /// Reference area in square meters
    pub reference_area_m2: f64,
    
    /// Hull form factor
    pub hull_form_factor: f64,
    
    /// Added mass coefficients
    pub added_mass: AddedMassCoefficients,
    
    /// Damping coefficients
    pub damping: DampingCoefficients,
}

/// Added mass coefficients for different motion directions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AddedMassCoefficients {
    /// Surge (forward/backward) added mass coefficient
    pub surge: f64,
    
    /// Sway (left/right) added mass coefficient
    pub sway: f64,
    
    /// Heave (up/down) added mass coefficient
    pub heave: f64,
    
    /// Roll added mass coefficient
    pub roll: f64,
    
    /// Pitch added mass coefficient
    pub pitch: f64,
    
    /// Yaw added mass coefficient
    pub yaw: f64,
}

/// Damping coefficients for different motion directions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DampingCoefficients {
    /// Linear damping coefficients
    pub linear: LinearDamping,
    
    /// Quadratic damping coefficients
    pub quadratic: QuadraticDamping,
}

/// Linear damping coefficients
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LinearDamping {
    /// Surge linear damping
    pub surge: f64,
    
    /// Sway linear damping
    pub sway: f64,
    
    /// Heave linear damping
    pub heave: f64,
    
    /// Roll linear damping
    pub roll: f64,
    
    /// Pitch linear damping
    pub pitch: f64,
    
    /// Yaw linear damping
    pub yaw: f64,
}

/// Quadratic damping coefficients
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct QuadraticDamping {
    /// Surge quadratic damping
    pub surge: f64,
    
    /// Sway quadratic damping
    pub sway: f64,
    
    /// Heave quadratic damping
    pub heave: f64,
    
    /// Roll quadratic damping
    pub roll: f64,
    
    /// Pitch quadratic damping
    pub pitch: f64,
    
    /// Yaw quadratic damping
    pub yaw: f64,
}

/// Flow characteristics around the vessel
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FlowCharacteristics {
    /// Reynolds number
    pub reynolds_number: f64,
    
    /// Flow regime (laminar, turbulent, etc.)
    pub flow_regime: FlowRegime,
    
    /// Boundary layer thickness in meters
    pub boundary_layer_thickness_m: f64,
    
    /// Wake characteristics
    pub wake: WakeCharacteristics,
}

/// Flow regime types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FlowRegime {
    /// Laminar flow
    Laminar,
    
    /// Transitional flow
    Transitional,
    
    /// Turbulent flow
    Turbulent,
}

/// Wake characteristics behind the vessel
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WakeCharacteristics {
    /// Wake width in meters
    pub width_m: f64,
    
    /// Wake length in meters
    pub length_m: f64,
    
    /// Velocity deficit in the wake
    pub velocity_deficit: f64,
    
    /// Turbulence intensity in the wake
    pub turbulence_intensity: f64,
}

impl HydrodynamicsModel {
    /// Create a submarine hydrodynamics model
    pub fn submarine(length_m: f64, beam_m: f64) -> Self {
        let reference_area = std::f64::consts::PI * (beam_m / 2.0).powi(2);
        
        Self {
            drag_coefficient: 0.08, // Typical submarine drag coefficient
            lift_coefficient: 0.0,  // Submarines typically have minimal lift
            reference_area_m2: reference_area,
            hull_form_factor: 1.15, // Typical submarine form factor
            added_mass: AddedMassCoefficients::submarine(),
            damping: DampingCoefficients::submarine(),
        }
    }
    
    /// Create a surface ship hydrodynamics model
    pub fn surface_ship(length_m: f64, beam_m: f64, draft_m: f64) -> Self {
        let reference_area = beam_m * draft_m;
        
        Self {
            drag_coefficient: 0.12, // Typical surface ship drag coefficient
            lift_coefficient: 0.05, // Some lift from hull shape
            reference_area_m2: reference_area,
            hull_form_factor: 1.25, // Typical surface ship form factor
            added_mass: AddedMassCoefficients::surface_ship(),
            damping: DampingCoefficients::surface_ship(),
        }
    }
    
    /// Calculate drag force
    pub fn calculate_drag_force(&self, velocity: &Velocity3D, water_density: f64) -> Vector3<f64> {
        let speed = velocity.magnitude();
        let drag_magnitude = 0.5 * water_density * self.drag_coefficient * 
                            self.reference_area_m2 * speed.powi(2);
        
        if speed > 0.0 {
            let velocity_unit = velocity.normalize();
            Vector3::new(
                -drag_magnitude * velocity_unit.x,
                -drag_magnitude * velocity_unit.y,
                -drag_magnitude * velocity_unit.z,
            )
        } else {
            Vector3::zeros()
        }
    }
    
    /// Calculate lift force
    pub fn calculate_lift_force(&self, velocity: &Velocity3D, water_density: f64, angle_of_attack: f64) -> Vector3<f64> {
        let speed = velocity.magnitude();
        let lift_magnitude = 0.5 * water_density * self.lift_coefficient * 
                            self.reference_area_m2 * speed.powi(2) * angle_of_attack.sin();
        
        // Lift is perpendicular to velocity direction
        if speed > 0.0 {
            Vector3::new(0.0, 0.0, lift_magnitude)
        } else {
            Vector3::zeros()
        }
    }
    
    /// Calculate Reynolds number
    pub fn calculate_reynolds_number(&self, velocity: &Velocity3D, characteristic_length: f64, kinematic_viscosity: f64) -> f64 {
        let speed = velocity.magnitude();
        speed * characteristic_length / kinematic_viscosity
    }
    
    /// Determine flow regime based on Reynolds number
    pub fn determine_flow_regime(&self, reynolds_number: f64) -> FlowRegime {
        if reynolds_number < 2300.0 {
            FlowRegime::Laminar
        } else if reynolds_number < 4000.0 {
            FlowRegime::Transitional
        } else {
            FlowRegime::Turbulent
        }
    }
    
    /// Calculate boundary layer thickness
    pub fn calculate_boundary_layer_thickness(&self, reynolds_number: f64, distance_from_bow: f64) -> f64 {
        // Simplified boundary layer calculation
        match self.determine_flow_regime(reynolds_number) {
            FlowRegime::Laminar => 5.0 * distance_from_bow / reynolds_number.sqrt(),
            FlowRegime::Transitional => 7.0 * distance_from_bow / reynolds_number.sqrt(),
            FlowRegime::Turbulent => 0.37 * distance_from_bow / reynolds_number.powf(0.2),
        }
    }
}

impl AddedMassCoefficients {
    /// Typical added mass coefficients for submarines
    pub fn submarine() -> Self {
        Self {
            surge: 0.1,
            sway: 0.8,
            heave: 0.8,
            roll: 0.1,
            pitch: 0.3,
            yaw: 0.3,
        }
    }
    
    /// Typical added mass coefficients for surface ships
    pub fn surface_ship() -> Self {
        Self {
            surge: 0.05,
            sway: 0.6,
            heave: 0.9,
            roll: 0.2,
            pitch: 0.4,
            yaw: 0.4,
        }
    }
}

impl DampingCoefficients {
    /// Typical damping coefficients for submarines
    pub fn submarine() -> Self {
        Self {
            linear: LinearDamping {
                surge: 0.02,
                sway: 0.1,
                heave: 0.1,
                roll: 0.05,
                pitch: 0.08,
                yaw: 0.08,
            },
            quadratic: QuadraticDamping {
                surge: 0.1,
                sway: 0.5,
                heave: 0.5,
                roll: 0.2,
                pitch: 0.3,
                yaw: 0.3,
            },
        }
    }
    
    /// Typical damping coefficients for surface ships
    pub fn surface_ship() -> Self {
        Self {
            linear: LinearDamping {
                surge: 0.01,
                sway: 0.08,
                heave: 0.15,
                roll: 0.1,
                pitch: 0.12,
                yaw: 0.1,
            },
            quadratic: QuadraticDamping {
                surge: 0.08,
                sway: 0.4,
                heave: 0.6,
                roll: 0.3,
                pitch: 0.4,
                yaw: 0.35,
            },
        }
    }
}

impl WakeCharacteristics {
    /// Calculate wake characteristics for a given vessel
    pub fn calculate(vessel_length: f64, vessel_beam: f64, speed_knots: f64) -> Self {
        let speed_ms = speed_knots * 0.514444; // Convert knots to m/s
        
        Self {
            width_m: vessel_beam * 2.0,
            length_m: vessel_length * 10.0 * (speed_ms / 10.0).sqrt(),
            velocity_deficit: 0.3 * (speed_ms / 15.0).min(1.0),
            turbulence_intensity: 0.1 + 0.05 * (speed_ms / 20.0).min(1.0),
        }
    }
}

impl Default for HydrodynamicsModel {
    fn default() -> Self {
        Self::submarine(100.0, 10.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_submarine_hydrodynamics() {
        let model = HydrodynamicsModel::submarine(100.0, 10.0);
        assert_eq!(model.drag_coefficient, 0.08);
        assert!(model.reference_area_m2 > 0.0);
    }
    
    #[test]
    fn test_drag_calculation() {
        let model = HydrodynamicsModel::submarine(100.0, 10.0);
        let velocity = Velocity3D::new(10.0, 0.0, 0.0);
        let water_density = 1025.0; // kg/m³
        
        let drag = model.calculate_drag_force(&velocity, water_density);
        assert!(drag.x < 0.0); // Drag opposes motion
        assert_eq!(drag.y, 0.0);
        assert_eq!(drag.z, 0.0);
    }
    
    #[test]
    fn test_reynolds_number() {
        let model = HydrodynamicsModel::submarine(100.0, 10.0);
        let velocity = Velocity3D::new(10.0, 0.0, 0.0);
        let characteristic_length = 100.0;
        let kinematic_viscosity = 1.0e-6; // m²/s for water
        
        let re = model.calculate_reynolds_number(&velocity, characteristic_length, kinematic_viscosity);
        assert!(re > 0.0);
        assert_eq!(model.determine_flow_regime(re), FlowRegime::Turbulent);
    }
    
    #[test]
    fn test_wake_characteristics() {
        let wake = WakeCharacteristics::calculate(100.0, 10.0, 20.0);
        assert!(wake.width_m > 0.0);
        assert!(wake.length_m > 0.0);
        assert!(wake.velocity_deficit >= 0.0);
        assert!(wake.turbulence_intensity >= 0.0);
    }
}
