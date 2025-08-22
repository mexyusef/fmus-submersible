//! Detection and sensor simulation for underwater vessels.
//!
//! This module provides models for sensor detection, target tracking,
//! and sensor fusion in underwater environments.

use serde::{Serialize, Deserialize};
use std::time::Duration;
use uuid::Uuid;
use crate::physics::Position3D;

/// Detection result from a sensor
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Detection {
    /// Unique detection ID
    pub id: Uuid,
    
    /// Sensor that made the detection
    pub sensor_id: String,
    
    /// Detected target ID (if known)
    pub target_id: Option<Uuid>,
    
    /// Detection position
    pub position: Position3D,
    
    /// Detection confidence (0.0 to 1.0)
    pub confidence: f64,
    
    /// Signal strength
    pub signal_strength: f64,
    
    /// Detection timestamp
    pub timestamp: Duration,
    
    /// Detection type
    pub detection_type: DetectionType,
}

/// Types of detections
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DetectionType {
    /// Acoustic detection
    Acoustic,
    
    /// Visual detection
    Visual,
    
    /// Radar detection
    Radar,
    
    /// Magnetic detection
    Magnetic,
    
    /// Thermal detection
    Thermal,
    
    /// Electronic detection
    Electronic,
}

/// Detection manager for tracking all detections
#[derive(Debug, Clone)]
pub struct DetectionManager {
    /// All active detections
    pub detections: Vec<Detection>,
    
    /// Detection history
    pub detection_history: Vec<Detection>,
    
    /// Maximum detection age before removal
    pub max_detection_age: Duration,
}

impl DetectionManager {
    /// Create a new detection manager
    pub fn new() -> Self {
        Self {
            detections: Vec::new(),
            detection_history: Vec::new(),
            max_detection_age: Duration::from_secs(300), // 5 minutes
        }
    }
    
    /// Add a new detection
    pub fn add_detection(&mut self, detection: Detection) {
        self.detections.push(detection.clone());
        self.detection_history.push(detection);
    }
    
    /// Update detections, removing old ones
    pub fn update(&mut self, current_time: Duration) {
        self.detections.retain(|detection| {
            current_time.saturating_sub(detection.timestamp) < self.max_detection_age
        });
    }
    
    /// Get detections by sensor
    pub fn get_detections_by_sensor(&self, sensor_id: &str) -> Vec<&Detection> {
        self.detections.iter()
            .filter(|d| d.sensor_id == sensor_id)
            .collect()
    }
    
    /// Get detections by target
    pub fn get_detections_by_target(&self, target_id: Uuid) -> Vec<&Detection> {
        self.detections.iter()
            .filter(|d| d.target_id == Some(target_id))
            .collect()
    }
}

impl Default for DetectionManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_detection_manager() {
        let mut manager = DetectionManager::new();
        
        let detection = Detection {
            id: Uuid::new_v4(),
            sensor_id: "sonar_1".to_string(),
            target_id: Some(Uuid::new_v4()),
            position: Position3D::new(1000.0, 500.0, -100.0),
            confidence: 0.8,
            signal_strength: 120.0,
            timestamp: Duration::from_secs(0),
            detection_type: DetectionType::Acoustic,
        };
        
        manager.add_detection(detection);
        assert_eq!(manager.detections.len(), 1);
        assert_eq!(manager.detection_history.len(), 1);
    }
}
