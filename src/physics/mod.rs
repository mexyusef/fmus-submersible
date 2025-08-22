//! Physics models and calculations for underwater vessel simulation.
//!
//! This module provides types and functions for realistic physics simulation
//! of underwater vessels, including buoyancy, hydrodynamics, stability, and
//! acoustic propagation.

use nalgebra::{Vector3, UnitQuaternion, Rotation3};
use serde::{Serialize, Deserialize};
use std::f64::consts::PI;

/// Buoyancy calculations for underwater vessels
pub mod buoyancy;
/// Hydrodynamics calculations for underwater vessels
pub mod hydrodynamics;
/// Stability calculations for underwater vessels
pub mod stability;
/// Acoustic propagation models
pub mod acoustic;
/// Thermal interactions
pub mod thermal;

/// 3D position in world coordinates (meters)
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Position3D {
    /// X coordinate (East-West, positive is East)
    pub x: f64,
    /// Y coordinate (North-South, positive is North)
    pub y: f64,
    /// Z coordinate (vertical, negative is below sea level)
    pub z: f64,
}

impl Position3D {
    /// Create a new position
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    
    /// Create a position at sea level (z = 0)
    pub fn at_surface(x: f64, y: f64) -> Self {
        Self { x, y, z: 0.0 }
    }
    
    /// Create a position at a specific depth
    pub fn at_depth(x: f64, y: f64, depth: f64) -> Self {
        Self { x, y, z: -depth }
    }
    
    /// Calculate distance to another position in meters
    pub fn distance_to(&self, other: &Position3D) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        let dz = self.z - other.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
    
    /// Calculate horizontal distance to another position in meters (ignoring depth)
    pub fn horizontal_distance_to(&self, other: &Position3D) -> f64 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
    
    /// Convert to a Vector3
    pub fn to_vector3(&self) -> Vector3<f64> {
        Vector3::new(self.x, self.y, self.z)
    }
}

impl Default for Position3D {
    fn default() -> Self {
        Self { x: 0.0, y: 0.0, z: 0.0 }
    }
}

impl From<Vector3<f64>> for Position3D {
    fn from(v: Vector3<f64>) -> Self {
        Self { x: v.x, y: v.y, z: v.z }
    }
}

/// 3D orientation (roll, pitch, yaw)
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Orientation {
    /// Roll in radians (rotation around x-axis)
    pub roll: f64,
    /// Pitch in radians (rotation around y-axis)
    pub pitch: f64,
    /// Yaw in radians (rotation around z-axis, i.e., compass heading)
    pub yaw: f64,
}

impl Orientation {
    /// Create a new orientation
    pub fn new(roll: f64, pitch: f64, yaw: f64) -> Self {
        Self { roll, pitch, yaw }
    }
    
    /// Create an orientation at 0, 0, 0 (level, facing north)
    pub fn zero() -> Self {
        Self { roll: 0.0, pitch: 0.0, yaw: 0.0 }
    }
    
    /// Create an orientation from degrees instead of radians
    pub fn from_degrees(roll_deg: f64, pitch_deg: f64, yaw_deg: f64) -> Self {
        Self {
            roll: roll_deg * PI / 180.0,
            pitch: pitch_deg * PI / 180.0,
            yaw: yaw_deg * PI / 180.0,
        }
    }
    
    /// Get roll in degrees
    pub fn roll_degrees(&self) -> f64 {
        self.roll * 180.0 / PI
    }
    
    /// Get pitch in degrees
    pub fn pitch_degrees(&self) -> f64 {
        self.pitch * 180.0 / PI
    }
    
    /// Get yaw in degrees (compass heading)
    pub fn heading_degrees(&self) -> f64 {
        let deg = self.yaw * 180.0 / PI;
        (deg + 360.0) % 360.0  // Normalize to 0-360 range
    }
    
    /// Convert to quaternion
    pub fn to_quaternion(&self) -> UnitQuaternion<f64> {
        // Order of rotations: yaw, pitch, roll (Z-Y-X)
        UnitQuaternion::from_euler_angles(self.roll, self.pitch, self.yaw)
    }
    
    /// Convert to rotation matrix
    pub fn to_rotation_matrix(&self) -> Rotation3<f64> {
        Rotation3::from_euler_angles(self.roll, self.pitch, self.yaw)
    }
    
    /// Get the forward vector (direction vessel is facing)
    pub fn forward_vector(&self) -> Vector3<f64> {
        // Forward is along the x-axis in local coordinates
        let local_forward = Vector3::new(1.0, 0.0, 0.0);
        self.to_rotation_matrix() * local_forward
    }
    
    /// Get the up vector
    pub fn up_vector(&self) -> Vector3<f64> {
        // Up is along the z-axis in local coordinates
        let local_up = Vector3::new(0.0, 0.0, 1.0);
        self.to_rotation_matrix() * local_up
    }
    
    /// Get the right vector
    pub fn right_vector(&self) -> Vector3<f64> {
        // Right is along the y-axis in local coordinates
        let local_right = Vector3::new(0.0, 1.0, 0.0);
        self.to_rotation_matrix() * local_right
    }
}

impl Default for Orientation {
    fn default() -> Self {
        Self::zero()
    }
}

/// 3D velocity (meters per second)
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Velocity3D {
    /// X component (East-West, positive is East)
    pub x: f64,
    /// Y component (North-South, positive is North)
    pub z: f64,
    /// Z component (vertical, negative is downward)
    pub y: f64,
}

impl Velocity3D {
    /// Create a new velocity
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
    
    /// Zero velocity
    pub fn zero() -> Self {
        Self { x: 0.0, y: 0.0, z: 0.0 }
    }
    
    /// Calculate the magnitude (speed) in m/s
    pub fn magnitude(&self) -> f64 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }
    
    /// Calculate the horizontal speed (ignoring vertical component)
    pub fn horizontal_speed(&self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    /// Normalize the velocity vector to unit length
    pub fn normalize(&self) -> Self {
        let mag = self.magnitude();
        if mag > 0.0 {
            Self::new(self.x / mag, self.y / mag, self.z / mag)
        } else {
            Self::zero()
        }
    }
    
    /// Convert to a Vector3
    pub fn to_vector3(&self) -> Vector3<f64> {
        Vector3::new(self.x, self.y, self.z)
    }
}

impl Default for Velocity3D {
    fn default() -> Self {
        Self::zero()
    }
}

impl From<Vector3<f64>> for Velocity3D {
    fn from(v: Vector3<f64>) -> Self {
        Self { x: v.x, y: v.y, z: v.z }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;
    
    #[test]
    fn test_position() {
        let p1 = Position3D::new(1.0, 2.0, -10.0);
        let p2 = Position3D::new(4.0, 6.0, -20.0);
        
        assert_eq!(p1.distance_to(&p2), 15.0);
        assert_eq!(p1.horizontal_distance_to(&p2), 5.0);
        
        let p3 = Position3D::at_depth(1.0, 2.0, 10.0);
        assert_eq!(p3.z, -10.0);
    }
    
    #[test]
    fn test_orientation() {
        let o1 = Orientation::new(0.0, 0.0, PI/2.0);
        
        assert_eq!(o1.heading_degrees(), 90.0);
        
        let forward = o1.forward_vector();
        // When yaw is 90 degrees (PI/2), forward should point along y-axis
        assert!(forward.x.abs() < 1e-10);
        assert!((forward.y - 1.0).abs() < 1e-10);
        assert!(forward.z.abs() < 1e-10);
        
        let o2 = Orientation::from_degrees(0.0, 30.0, 0.0);
        assert_eq!(o2.pitch_degrees(), 30.0);
        
        let forward2 = o2.forward_vector();
        // When pitch is 30 degrees, forward should have z component
        assert!((forward2.x - forward2.z.atan().cos()).abs() < 1e-10);
    }
    
    #[test]
    fn test_velocity() {
        let v1 = Velocity3D::new(3.0, 4.0, 0.0);
        assert_eq!(v1.magnitude(), 5.0);
        assert_eq!(v1.horizontal_speed(), 5.0);
        
        let v2 = Velocity3D::new(3.0, 0.0, 4.0);
        assert_eq!(v2.magnitude(), 5.0);
        assert_eq!(v2.horizontal_speed(), 3.0);
    }
} 