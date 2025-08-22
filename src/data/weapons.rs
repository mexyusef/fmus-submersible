//! Weapons database for underwater vessels.

use serde::{Serialize, Deserialize};
use crate::data::countries::Country;

/// Weapon entry in database
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeaponEntry {
    pub name: String,
    pub country: Country,
    pub weapon_type: String,
    pub range_km: f64,
}

/// Weapons database
pub struct WeaponsDatabase {
    weapons: Vec<WeaponEntry>,
}

impl WeaponsDatabase {
    pub fn new() -> Self {
        Self {
            weapons: vec![
                WeaponEntry {
                    name: "Mk 48 ADCAP".to_string(),
                    country: Country::UnitedStates,
                    weapon_type: "Torpedo".to_string(),
                    range_km: 50.0,
                },
            ],
        }
    }
    
    pub fn get_all(&self) -> &[WeaponEntry] {
        &self.weapons
    }
}

impl Default for WeaponsDatabase {
    fn default() -> Self {
        Self::new()
    }
}
