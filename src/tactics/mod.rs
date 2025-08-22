//! Tactical operations for underwater vessels.

use serde::{Serialize, Deserialize};

/// Tactical operation types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TacticalOperation {
    Patrol,
    Ambush,
    Wolfpack,
    MineOperation,
    Intelligence,
}

/// Tactical manager
pub struct TacticalManager {
    operations: Vec<TacticalOperation>,
}

impl TacticalManager {
    pub fn new() -> Self {
        Self {
            operations: Vec::new(),
        }
    }
}

impl Default for TacticalManager {
    fn default() -> Self {
        Self::new()
    }
}
