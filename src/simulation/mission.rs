//! Mission planning and execution for underwater vessels.
//!
//! This module provides models for mission objectives, waypoint navigation,
//! and mission status tracking.

use serde::{Serialize, Deserialize};
use std::time::Duration;
use uuid::Uuid;
use crate::physics::Position3D;

/// Mission definition
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mission {
    /// Mission ID
    pub id: Uuid,
    
    /// Mission name
    pub name: String,
    
    /// Mission type
    pub mission_type: MissionType,
    
    /// Mission objectives
    pub objectives: Vec<MissionObjective>,
    
    /// Mission waypoints
    pub waypoints: Vec<Waypoint>,
    
    /// Mission status
    pub status: MissionStatus,
    
    /// Start time
    pub start_time: Option<Duration>,
    
    /// End time
    pub end_time: Option<Duration>,
    
    /// Assigned vessels
    pub assigned_vessels: Vec<Uuid>,
}

/// Types of missions
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MissionType {
    /// Patrol mission
    Patrol,
    
    /// Reconnaissance mission
    Reconnaissance,
    
    /// Search and rescue
    SearchAndRescue,
    
    /// Anti-submarine warfare
    AntiSubmarineWarfare,
    
    /// Mine warfare
    MineWarfare,
    
    /// Escort mission
    Escort,
    
    /// Training mission
    Training,
    
    /// Custom mission type
    Custom(String),
}

/// Mission objective
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MissionObjective {
    /// Objective ID
    pub id: Uuid,
    
    /// Objective description
    pub description: String,
    
    /// Objective type
    pub objective_type: ObjectiveType,
    
    /// Target position (if applicable)
    pub target_position: Option<Position3D>,
    
    /// Objective status
    pub status: ObjectiveStatus,
    
    /// Priority (1 = highest, 10 = lowest)
    pub priority: u8,
}

/// Types of objectives
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ObjectiveType {
    /// Navigate to position
    NavigateTo,
    
    /// Search area
    SearchArea,
    
    /// Destroy target
    DestroyTarget,
    
    /// Protect asset
    ProtectAsset,
    
    /// Collect intelligence
    CollectIntelligence,
    
    /// Deploy equipment
    DeployEquipment,
    
    /// Custom objective
    Custom(String),
}

/// Objective completion status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ObjectiveStatus {
    /// Not started
    NotStarted,
    
    /// In progress
    InProgress,
    
    /// Completed successfully
    Completed,
    
    /// Failed
    Failed,
    
    /// Cancelled
    Cancelled,
}

/// Navigation waypoint
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Waypoint {
    /// Waypoint ID
    pub id: Uuid,
    
    /// Waypoint position
    pub position: Position3D,
    
    /// Desired speed at waypoint (knots)
    pub speed_knots: f64,
    
    /// Desired depth at waypoint (meters)
    pub depth_m: f64,
    
    /// Loiter time at waypoint (seconds)
    pub loiter_time_s: u32,
    
    /// Waypoint type
    pub waypoint_type: WaypointType,
    
    /// Whether this waypoint has been reached
    pub reached: bool,
}

/// Types of waypoints
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum WaypointType {
    /// Navigation waypoint
    Navigation,
    
    /// Search pattern start
    SearchStart,
    
    /// Search pattern end
    SearchEnd,
    
    /// Patrol station
    PatrolStation,
    
    /// Rendezvous point
    Rendezvous,
    
    /// Custom waypoint type
    Custom(String),
}

/// Mission status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MissionStatus {
    /// Mission is planned but not started
    Planned,
    
    /// Mission is active
    Active,
    
    /// Mission is paused
    Paused,
    
    /// Mission completed successfully
    Completed,
    
    /// Mission failed
    Failed,
    
    /// Mission was aborted
    Aborted,
    
    /// Mission is cancelled
    Cancelled,
}

/// Mission manager for tracking all missions
#[derive(Debug, Clone)]
pub struct MissionManager {
    /// All missions
    pub missions: Vec<Mission>,
    
    /// Active missions
    pub active_missions: Vec<Uuid>,
}

impl MissionManager {
    /// Create a new mission manager
    pub fn new() -> Self {
        Self {
            missions: Vec::new(),
            active_missions: Vec::new(),
        }
    }
    
    /// Add a new mission
    pub fn add_mission(&mut self, mission: Mission) {
        self.missions.push(mission);
    }
    
    /// Start a mission
    pub fn start_mission(&mut self, mission_id: Uuid, start_time: Duration) {
        if let Some(mission) = self.missions.iter_mut().find(|m| m.id == mission_id) {
            mission.status = MissionStatus::Active;
            mission.start_time = Some(start_time);
            self.active_missions.push(mission_id);
        }
    }
    
    /// Complete a mission
    pub fn complete_mission(&mut self, mission_id: Uuid, end_time: Duration) {
        if let Some(mission) = self.missions.iter_mut().find(|m| m.id == mission_id) {
            mission.status = MissionStatus::Completed;
            mission.end_time = Some(end_time);
            self.active_missions.retain(|&id| id != mission_id);
        }
    }
    
    /// Get missions for a vessel
    pub fn get_missions_for_vessel(&self, vessel_id: Uuid) -> Vec<&Mission> {
        self.missions.iter()
            .filter(|mission| mission.assigned_vessels.contains(&vessel_id))
            .collect()
    }
    
    /// Get active missions
    pub fn get_active_missions(&self) -> Vec<&Mission> {
        self.missions.iter()
            .filter(|mission| mission.status == MissionStatus::Active)
            .collect()
    }
    
    /// Update mission progress
    pub fn update_mission_progress(&mut self, mission_id: Uuid, vessel_position: Position3D) {
        if let Some(mission) = self.missions.iter_mut().find(|m| m.id == mission_id) {
            // Check waypoint progress
            for waypoint in &mut mission.waypoints {
                if !waypoint.reached {
                    let distance = vessel_position.distance_to(&waypoint.position);
                    if distance < 100.0 { // Within 100 meters
                        waypoint.reached = true;
                        break;
                    }
                }
            }
            
            // Check if all waypoints reached
            if mission.waypoints.iter().all(|w| w.reached) {
                // Check if all objectives completed
                let all_objectives_complete = mission.objectives.iter()
                    .all(|obj| obj.status == ObjectiveStatus::Completed);
                
                if all_objectives_complete {
                    mission.status = MissionStatus::Completed;
                    self.active_missions.retain(|&id| id != mission_id);
                }
            }
        }
    }
}

impl Mission {
    /// Create a new patrol mission
    pub fn patrol(name: String, patrol_area: Vec<Position3D>) -> Self {
        let id = Uuid::new_v4();
        let waypoints = patrol_area.into_iter()
            .map(|pos| Waypoint {
                id: Uuid::new_v4(),
                position: pos,
                speed_knots: 8.0,
                depth_m: 50.0,
                loiter_time_s: 300,
                waypoint_type: WaypointType::PatrolStation,
                reached: false,
            })
            .collect();
        
        Self {
            id,
            name,
            mission_type: MissionType::Patrol,
            objectives: vec![
                MissionObjective {
                    id: Uuid::new_v4(),
                    description: "Patrol assigned area".to_string(),
                    objective_type: ObjectiveType::SearchArea,
                    target_position: None,
                    status: ObjectiveStatus::NotStarted,
                    priority: 3,
                }
            ],
            waypoints,
            status: MissionStatus::Planned,
            start_time: None,
            end_time: None,
            assigned_vessels: Vec::new(),
        }
    }
    
    /// Create a reconnaissance mission
    pub fn reconnaissance(name: String, target_position: Position3D) -> Self {
        let id = Uuid::new_v4();
        
        Self {
            id,
            name,
            mission_type: MissionType::Reconnaissance,
            objectives: vec![
                MissionObjective {
                    id: Uuid::new_v4(),
                    description: "Gather intelligence on target".to_string(),
                    objective_type: ObjectiveType::CollectIntelligence,
                    target_position: Some(target_position),
                    status: ObjectiveStatus::NotStarted,
                    priority: 1,
                }
            ],
            waypoints: vec![
                Waypoint {
                    id: Uuid::new_v4(),
                    position: target_position,
                    speed_knots: 6.0,
                    depth_m: 100.0,
                    loiter_time_s: 1800, // 30 minutes
                    waypoint_type: WaypointType::Navigation,
                    reached: false,
                }
            ],
            status: MissionStatus::Planned,
            start_time: None,
            end_time: None,
            assigned_vessels: Vec::new(),
        }
    }
}

impl Default for MissionManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_mission_creation() {
        let patrol_area = vec![
            Position3D::new(0.0, 0.0, -50.0),
            Position3D::new(1000.0, 0.0, -50.0),
            Position3D::new(1000.0, 1000.0, -50.0),
            Position3D::new(0.0, 1000.0, -50.0),
        ];
        
        let mission = Mission::patrol("Test Patrol".to_string(), patrol_area);
        assert_eq!(mission.mission_type, MissionType::Patrol);
        assert_eq!(mission.waypoints.len(), 4);
        assert_eq!(mission.objectives.len(), 1);
    }
    
    #[test]
    fn test_mission_manager() {
        let mut manager = MissionManager::new();
        
        let mission = Mission::reconnaissance(
            "Test Recon".to_string(),
            Position3D::new(500.0, 500.0, -100.0)
        );
        let mission_id = mission.id;
        
        manager.add_mission(mission);
        manager.start_mission(mission_id, Duration::from_secs(0));
        
        assert_eq!(manager.active_missions.len(), 1);
        assert_eq!(manager.get_active_missions().len(), 1);
    }
}
