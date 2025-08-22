//! Damage modeling for underwater vessels.
//!
//! This module provides models for damage assessment, system failures,
//! and vessel survivability in combat scenarios.

use serde::{Serialize, Deserialize};
use std::collections::HashMap;
use uuid::Uuid;

/// Damage assessment for a vessel
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DamageAssessment {
    /// Vessel ID
    pub vessel_id: Uuid,
    
    /// Overall hull integrity (0.0 to 1.0)
    pub hull_integrity: f64,
    
    /// System damage levels
    pub system_damage: HashMap<String, SystemDamage>,
    
    /// Flooding status
    pub flooding: FloodingStatus,
    
    /// Fire status
    pub fire_status: FireStatus,
    
    /// Overall vessel status
    pub vessel_status: VesselStatus,
}

/// Damage to a specific system
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SystemDamage {
    /// System name
    pub system_name: String,
    
    /// Damage level (0.0 = no damage, 1.0 = destroyed)
    pub damage_level: f64,
    
    /// System operational status
    pub operational: bool,
    
    /// Repair time estimate in hours
    pub repair_time_hours: f64,
}

/// Flooding status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FloodingStatus {
    /// Is vessel flooding
    pub is_flooding: bool,
    
    /// Flooding rate in cubic meters per minute
    pub flooding_rate_m3_per_min: f64,
    
    /// Affected compartments
    pub affected_compartments: Vec<String>,
    
    /// Damage control effectiveness
    pub damage_control_effectiveness: f64,
}

/// Fire status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FireStatus {
    /// Is there a fire
    pub is_on_fire: bool,
    
    /// Fire locations
    pub fire_locations: Vec<String>,
    
    /// Fire intensity (0.0 to 1.0)
    pub fire_intensity: f64,
    
    /// Firefighting effectiveness
    pub firefighting_effectiveness: f64,
}

/// Overall vessel status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VesselStatus {
    /// Vessel is fully operational
    Operational,
    
    /// Vessel is damaged but operational
    DamagedOperational,
    
    /// Vessel is heavily damaged
    HeavilyDamaged,
    
    /// Vessel is mission-killed (unable to fight)
    MissionKilled,
    
    /// Vessel is sinking
    Sinking,
    
    /// Vessel is sunk
    Sunk,
    
    /// Vessel has been abandoned
    Abandoned,
}

/// Damage manager for tracking vessel damage
#[derive(Debug, Clone)]
pub struct DamageManager {
    /// Damage assessments for all vessels
    pub vessel_damage: HashMap<Uuid, DamageAssessment>,
}

impl DamageManager {
    /// Create a new damage manager
    pub fn new() -> Self {
        Self {
            vessel_damage: HashMap::new(),
        }
    }
    
    /// Initialize damage assessment for a vessel
    pub fn initialize_vessel(&mut self, vessel_id: Uuid) {
        let assessment = DamageAssessment {
            vessel_id,
            hull_integrity: 1.0,
            system_damage: HashMap::new(),
            flooding: FloodingStatus::none(),
            fire_status: FireStatus::none(),
            vessel_status: VesselStatus::Operational,
        };
        
        self.vessel_damage.insert(vessel_id, assessment);
    }
    
    /// Apply damage to a vessel
    pub fn apply_damage(&mut self, vessel_id: Uuid, damage_amount: f64, damage_type: DamageType) {
        if let Some(assessment) = self.vessel_damage.get_mut(&vessel_id) {
            match damage_type {
                DamageType::Hull => {
                    assessment.hull_integrity = (assessment.hull_integrity - damage_amount).max(0.0);
                    
                    // Check for flooding
                    if assessment.hull_integrity < 0.8 {
                        assessment.flooding.is_flooding = true;
                        assessment.flooding.flooding_rate_m3_per_min = (1.0 - assessment.hull_integrity) * 10.0;
                    }
                },
                DamageType::System(system_name) => {
                    let system_damage = assessment.system_damage.entry(system_name.clone())
                        .or_insert_with(|| SystemDamage::new(&system_name));
                    
                    system_damage.damage_level = (system_damage.damage_level + damage_amount).min(1.0);
                    system_damage.operational = system_damage.damage_level < 0.5;
                },
                DamageType::Fire => {
                    assessment.fire_status.is_on_fire = true;
                    assessment.fire_status.fire_intensity = (assessment.fire_status.fire_intensity + damage_amount).min(1.0);
                },
            }
            
            // Update overall vessel status
            let hull_integrity = assessment.hull_integrity;
            let system_damage_count = assessment.system_damage.values()
                .filter(|damage| !damage.operational && damage.damage_level > 0.7)
                .count();

            let new_status = if hull_integrity <= 0.0 {
                VesselStatus::Sunk
            } else if hull_integrity < 0.2 || assessment.flooding.flooding_rate_m3_per_min > 50.0 {
                VesselStatus::Sinking
            } else if system_damage_count >= 3 {
                VesselStatus::MissionKilled
            } else if hull_integrity < 0.5 || system_damage_count >= 1 {
                VesselStatus::HeavilyDamaged
            } else if hull_integrity < 0.8 || !assessment.system_damage.is_empty() {
                VesselStatus::DamagedOperational
            } else {
                VesselStatus::Operational
            };

            assessment.vessel_status = new_status;
        }
    }
    
    /// Assess overall vessel status based on damage
    fn assess_vessel_status(&self, assessment: &DamageAssessment) -> VesselStatus {
        if assessment.hull_integrity <= 0.0 {
            return VesselStatus::Sunk;
        }
        
        if assessment.hull_integrity < 0.2 || assessment.flooding.flooding_rate_m3_per_min > 50.0 {
            return VesselStatus::Sinking;
        }
        
        let critical_systems_damaged = assessment.system_damage.values()
            .filter(|damage| !damage.operational && damage.damage_level > 0.7)
            .count();
        
        if critical_systems_damaged >= 3 {
            return VesselStatus::MissionKilled;
        }
        
        if assessment.hull_integrity < 0.5 || critical_systems_damaged >= 1 {
            return VesselStatus::HeavilyDamaged;
        }
        
        if assessment.hull_integrity < 0.8 || !assessment.system_damage.is_empty() {
            return VesselStatus::DamagedOperational;
        }
        
        VesselStatus::Operational
    }
    
    /// Get damage assessment for a vessel
    pub fn get_damage_assessment(&self, vessel_id: Uuid) -> Option<&DamageAssessment> {
        self.vessel_damage.get(&vessel_id)
    }
    
    /// Check if vessel is operational
    pub fn is_vessel_operational(&self, vessel_id: Uuid) -> bool {
        self.vessel_damage.get(&vessel_id)
            .map(|assessment| matches!(assessment.vessel_status, 
                VesselStatus::Operational | VesselStatus::DamagedOperational))
            .unwrap_or(false)
    }
}

/// Types of damage
#[derive(Debug, Clone, PartialEq)]
pub enum DamageType {
    /// Hull damage
    Hull,
    
    /// System damage
    System(String),
    
    /// Fire damage
    Fire,
}

impl SystemDamage {
    /// Create new system damage
    pub fn new(system_name: &str) -> Self {
        Self {
            system_name: system_name.to_string(),
            damage_level: 0.0,
            operational: true,
            repair_time_hours: 0.0,
        }
    }
}

impl FloodingStatus {
    /// No flooding
    pub fn none() -> Self {
        Self {
            is_flooding: false,
            flooding_rate_m3_per_min: 0.0,
            affected_compartments: Vec::new(),
            damage_control_effectiveness: 1.0,
        }
    }
}

impl FireStatus {
    /// No fire
    pub fn none() -> Self {
        Self {
            is_on_fire: false,
            fire_locations: Vec::new(),
            fire_intensity: 0.0,
            firefighting_effectiveness: 1.0,
        }
    }
}

impl Default for DamageManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_damage_manager() {
        let mut manager = DamageManager::new();
        let vessel_id = Uuid::new_v4();
        
        manager.initialize_vessel(vessel_id);
        assert!(manager.is_vessel_operational(vessel_id));
        
        // Apply hull damage
        manager.apply_damage(vessel_id, 0.3, DamageType::Hull);
        
        let assessment = manager.get_damage_assessment(vessel_id).unwrap();
        assert_eq!(assessment.hull_integrity, 0.7);
        assert_eq!(assessment.vessel_status, VesselStatus::DamagedOperational);
    }
    
    #[test]
    fn test_system_damage() {
        let mut manager = DamageManager::new();
        let vessel_id = Uuid::new_v4();
        
        manager.initialize_vessel(vessel_id);
        manager.apply_damage(vessel_id, 0.6, DamageType::System("Propulsion".to_string()));
        
        let assessment = manager.get_damage_assessment(vessel_id).unwrap();
        let propulsion_damage = assessment.system_damage.get("Propulsion").unwrap();
        assert_eq!(propulsion_damage.damage_level, 0.6);
        assert!(!propulsion_damage.operational);
    }
}
