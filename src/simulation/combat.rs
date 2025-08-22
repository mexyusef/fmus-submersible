//! Combat simulation for underwater vessels.
//!
//! This module provides models for weapon engagement, damage calculation,
//! and combat resolution in underwater environments.

use serde::{Serialize, Deserialize};
use std::time::Duration;
use uuid::Uuid;
use crate::physics::Position3D;

/// Combat engagement between vessels
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CombatEngagement {
    /// Engagement ID
    pub id: Uuid,
    
    /// Attacking vessel
    pub attacker_id: Uuid,
    
    /// Target vessel
    pub target_id: Uuid,
    
    /// Weapon used
    pub weapon_type: String,
    
    /// Engagement start time
    pub start_time: Duration,
    
    /// Engagement status
    pub status: EngagementStatus,
    
    /// Hit probability
    pub hit_probability: f64,
    
    /// Damage potential
    pub damage_potential: f64,
}

/// Status of a combat engagement
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EngagementStatus {
    /// Engagement is active
    Active,
    
    /// Weapon hit target
    Hit,
    
    /// Weapon missed target
    Miss,
    
    /// Engagement was aborted
    Aborted,
    
    /// Weapon intercepted
    Intercepted,
}

/// Combat manager for tracking all engagements
#[derive(Debug, Clone)]
pub struct CombatManager {
    /// Active engagements
    pub engagements: Vec<CombatEngagement>,
    
    /// Completed engagements
    pub engagement_history: Vec<CombatEngagement>,
}

impl CombatManager {
    /// Create a new combat manager
    pub fn new() -> Self {
        Self {
            engagements: Vec::new(),
            engagement_history: Vec::new(),
        }
    }
    
    /// Start a new engagement
    pub fn start_engagement(&mut self, engagement: CombatEngagement) {
        self.engagements.push(engagement);
    }
    
    /// Update all active engagements
    pub fn update(&mut self, _current_time: Duration) {
        // Process active engagements
        let mut completed = Vec::new();
        
        for (index, engagement) in self.engagements.iter_mut().enumerate() {
            // Simplified engagement resolution
            if engagement.status == EngagementStatus::Active {
                // Determine hit or miss based on probability
                if rand::random::<f64>() < engagement.hit_probability {
                    engagement.status = EngagementStatus::Hit;
                } else {
                    engagement.status = EngagementStatus::Miss;
                }
                completed.push(index);
            }
        }
        
        // Move completed engagements to history
        for index in completed.into_iter().rev() {
            let engagement = self.engagements.remove(index);
            self.engagement_history.push(engagement);
        }
    }
    
    /// Get engagements involving a specific vessel
    pub fn get_engagements_for_vessel(&self, vessel_id: Uuid) -> Vec<&CombatEngagement> {
        self.engagements.iter()
            .filter(|e| e.attacker_id == vessel_id || e.target_id == vessel_id)
            .collect()
    }
}

impl Default for CombatManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_combat_manager() {
        let mut manager = CombatManager::new();
        
        let engagement = CombatEngagement {
            id: Uuid::new_v4(),
            attacker_id: Uuid::new_v4(),
            target_id: Uuid::new_v4(),
            weapon_type: "Torpedo".to_string(),
            start_time: Duration::from_secs(0),
            status: EngagementStatus::Active,
            hit_probability: 0.7,
            damage_potential: 100.0,
        };
        
        manager.start_engagement(engagement);
        assert_eq!(manager.engagements.len(), 1);
    }
}
