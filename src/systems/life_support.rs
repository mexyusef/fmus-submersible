//! Life support systems for crewed underwater vessels.
//!
//! This module defines the life support systems required for human crews
//! on underwater vessels, including air supply, CO2 scrubbing, and more.

use serde::{Serialize, Deserialize};
use std::time::Duration;

/// Life support system for crewed vessels
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LifeSupportSystem {
    /// Maximum crew capacity
    pub max_crew: u32,
    
    /// Maximum mission duration in days
    pub max_mission_days: u32,
    
    /// Oxygen generation capacity in person-days
    pub oxygen_capacity: u32,
    
    /// CO2 scrubbing capacity in person-days
    pub co2_scrubbing_capacity: u32,
    
    /// Fresh water capacity in liters
    pub water_capacity: u32,
    
    /// Food supplies in person-days
    pub food_supplies: u32,
    
    /// Whether the system has atmospheric regeneration
    pub has_atmospheric_regeneration: bool,
    
    /// Whether the system has water recycling
    pub has_water_recycling: bool,
    
    /// Emergency life support duration in hours
    pub emergency_duration_hours: u32,
}

impl LifeSupportSystem {
    /// Create a new life support system
    pub fn new(max_crew: u32, max_mission_days: u32) -> Self {
        Self {
            max_crew,
            max_mission_days,
            oxygen_capacity: max_crew * max_mission_days,
            co2_scrubbing_capacity: max_crew * max_mission_days,
            water_capacity: max_crew * max_mission_days * 5, // 5 liters per person per day
            food_supplies: max_crew * max_mission_days,
            has_atmospheric_regeneration: false,
            has_water_recycling: false,
            emergency_duration_hours: 72, // 3 days emergency supply
        }
    }
    
    /// Calculate the maximum mission duration for a given crew size
    pub fn max_duration_for_crew(&self, crew_size: u32) -> Duration {
        if crew_size == 0 {
            return Duration::from_secs(u64::MAX);
        }
        
        let mut limiting_days = self.max_mission_days;
        
        // Check oxygen capacity
        let oxygen_days = self.oxygen_capacity / crew_size;
        limiting_days = limiting_days.min(oxygen_days);
        
        // Check CO2 scrubbing capacity
        let co2_days = self.co2_scrubbing_capacity / crew_size;
        limiting_days = limiting_days.min(co2_days);
        
        // Check water capacity (without recycling)
        if !self.has_water_recycling {
            let water_days = self.water_capacity / (crew_size * 5);
            limiting_days = limiting_days.min(water_days);
        }
        
        // Check food supplies
        let food_days = self.food_supplies / crew_size;
        limiting_days = limiting_days.min(food_days);
        
        Duration::from_secs(limiting_days as u64 * 24 * 60 * 60)
    }
    
    /// Check if the system can support a given crew size for a given duration
    pub fn can_support(&self, crew_size: u32, days: u32) -> bool {
        if crew_size == 0 {
            return true;
        }
        
        if crew_size > self.max_crew {
            return false;
        }
        
        let max_days = self.max_duration_for_crew(crew_size).as_secs() / (24 * 60 * 60);
        max_days as u32 >= days
    }
    
    /// Calculate remaining duration for a given crew size and current supply levels
    pub fn remaining_duration(&self, crew_size: u32, 
                              oxygen_remaining: f64, 
                              co2_capacity_remaining: f64,
                              water_remaining: f64,
                              food_remaining: f64) -> Duration {
        if crew_size == 0 {
            return Duration::from_secs(u64::MAX);
        }
        
        let oxygen_days = (self.oxygen_capacity as f64 * oxygen_remaining) / crew_size as f64;
        let co2_days = (self.co2_scrubbing_capacity as f64 * co2_capacity_remaining) / crew_size as f64;
        let water_days = if self.has_water_recycling {
            f64::MAX
        } else {
            (self.water_capacity as f64 * water_remaining) / (crew_size as f64 * 5.0)
        };
        let food_days = (self.food_supplies as f64 * food_remaining) / crew_size as f64;
        
        let limiting_days = oxygen_days.min(co2_days).min(water_days).min(food_days);
        Duration::from_secs((limiting_days * 24.0 * 60.0 * 60.0) as u64)
    }
    
    /// Get the consumption rate of oxygen per day for a given crew size
    pub fn oxygen_consumption_rate(&self, crew_size: u32) -> f64 {
        if self.has_atmospheric_regeneration {
            0.1 * crew_size as f64 // Only 10% of normal consumption with regeneration
        } else {
            crew_size as f64
        }
    }
    
    /// Get the consumption rate of CO2 scrubbing capacity per day for a given crew size
    pub fn co2_scrubbing_consumption_rate(&self, crew_size: u32) -> f64 {
        if self.has_atmospheric_regeneration {
            0.1 * crew_size as f64 // Only 10% of normal consumption with regeneration
        } else {
            crew_size as f64
        }
    }
    
    /// Get the consumption rate of water per day for a given crew size (in liters)
    pub fn water_consumption_rate(&self, crew_size: u32) -> f64 {
        if self.has_water_recycling {
            0.5 * crew_size as f64 // Only 0.5 liters per person with recycling
        } else {
            5.0 * crew_size as f64 // 5 liters per person without recycling
        }
    }
    
    /// Get the consumption rate of food per day for a given crew size
    pub fn food_consumption_rate(&self, crew_size: u32) -> f64 {
        crew_size as f64
    }
    
    /// Check if the system is in emergency mode
    pub fn is_in_emergency_mode(&self, 
                                oxygen_remaining: f64, 
                                co2_capacity_remaining: f64,
                                water_remaining: f64,
                                food_remaining: f64) -> bool {
        oxygen_remaining < 0.1 || co2_capacity_remaining < 0.1 || 
        water_remaining < 0.1 || food_remaining < 0.1
    }
}

impl Default for LifeSupportSystem {
    fn default() -> Self {
        Self {
            max_crew: 50,
            max_mission_days: 90,
            oxygen_capacity: 4500, // 50 crew * 90 days
            co2_scrubbing_capacity: 4500,
            water_capacity: 22500, // 50 crew * 90 days * 5 liters
            food_supplies: 4500,
            has_atmospheric_regeneration: true,
            has_water_recycling: true,
            emergency_duration_hours: 72,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_life_support_duration() {
        let system = LifeSupportSystem::new(20, 30);
        
        // No crew should give unlimited duration
        assert_eq!(system.max_duration_for_crew(0).as_secs(), u64::MAX);
        
        // Full crew should give exactly the designed duration
        let full_duration = system.max_duration_for_crew(20);
        assert_eq!(full_duration.as_secs(), 30 * 24 * 60 * 60);
        
        // Half crew should give twice the duration
        let half_duration = system.max_duration_for_crew(10);
        assert_eq!(half_duration.as_secs(), 60 * 24 * 60 * 60);
        
        // Double crew should give half the duration (or less)
        let double_duration = system.max_duration_for_crew(40);
        assert!(double_duration.as_secs() <= 15 * 24 * 60 * 60);
    }
    
    #[test]
    fn test_life_support_capabilities() {
        let mut system = LifeSupportSystem::new(20, 30);
        
        // System without recycling
        assert!(!system.has_water_recycling);
        assert!(!system.has_atmospheric_regeneration);
        
        // Water consumption should be 5 liters per person per day
        assert_eq!(system.water_consumption_rate(10), 50.0);
        
        // Enable recycling
        system.has_water_recycling = true;
        system.has_atmospheric_regeneration = true;
        
        // Water consumption should now be much lower
        assert_eq!(system.water_consumption_rate(10), 5.0);
        
        // Oxygen consumption should also be lower
        assert_eq!(system.oxygen_consumption_rate(10), 1.0);
    }
    
    #[test]
    fn test_remaining_duration() {
        let mut system = LifeSupportSystem::new(10, 30);
        
        // Full supplies
        let full_duration = system.remaining_duration(10, 1.0, 1.0, 1.0, 1.0);
        assert_eq!(full_duration.as_secs(), 30 * 24 * 60 * 60);
        
        // Half supplies
        let half_duration = system.remaining_duration(10, 0.5, 0.5, 0.5, 0.5);
        assert_eq!(half_duration.as_secs(), 15 * 24 * 60 * 60);
        
        // With water recycling, water shouldn't be the limiting factor
        system.has_water_recycling = true;
        let water_limited = system.remaining_duration(10, 1.0, 1.0, 0.1, 1.0);
        assert_eq!(water_limited, full_duration); // Not limited by water
        
        // Food should still be a limiting factor
        let food_limited = system.remaining_duration(10, 1.0, 1.0, 1.0, 0.1);
        assert_eq!(food_limited.as_secs(), 3 * 24 * 60 * 60); // 10% of 30 days
    }
} 