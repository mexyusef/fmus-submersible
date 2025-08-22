//! Automation systems for underwater vessels.
//!
//! This module defines the automation capabilities of underwater vessels,
//! from manual control to fully autonomous operation.

use serde::{Serialize, Deserialize};
use strum_macros::{Display, EnumString};

/// Levels of automation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Display, EnumString)]
pub enum AutomationLevel {
    /// Fully manual operation requiring human operators
    Manual,
    
    /// Remote operation by human operators
    RemoteControlled,
    
    /// Semi-autonomous operation with human oversight
    SemiAutonomous,
    
    /// Fully autonomous operation
    FullyAutonomous,
    
    /// Coordinated autonomous operation with other vessels
    Swarm,
}

impl Default for AutomationLevel {
    fn default() -> Self {
        AutomationLevel::Manual
    }
}

/// Automation system for vessel operations
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutomationSystem {
    /// Current automation level
    pub level: AutomationLevel,

    /// Automated systems
    pub automated_systems: Vec<String>,

    /// System status
    pub status: AutomationStatus,
}

/// Automation system status
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AutomationStatus {
    /// System is operational
    Operational,

    /// System is in maintenance mode
    Maintenance,

    /// System has failed
    Failed,
}

impl AutomationSystem {
    /// Create a new automation system
    pub fn new(level: AutomationLevel) -> Self {
        Self {
            level,
            automated_systems: Vec::new(),
            status: AutomationStatus::Operational,
        }
    }
}

impl Default for AutomationSystem {
    fn default() -> Self {
        Self::new(AutomationLevel::Manual)
    }
}