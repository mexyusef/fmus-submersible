//! Power generation and management systems for underwater vessels.
//!
//! This module defines the power plant systems that provide electrical and
//! mechanical power to underwater vessels, including nuclear reactors,
//! diesel generators, fuel cells, and battery systems.

use serde::{Serialize, Deserialize};
use strum_macros::{Display, EnumString};

/// Power plant system for a vessel
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PowerPlant {
    /// Type of power generation
    pub power_type: PowerType,
    
    /// Total power capacity in kilowatts
    pub capacity_kw: f64,
    
    /// Current power generation rate in kilowatts
    pub generation_rate_kw: f64,
    
    /// Fuel capacity (if applicable)
    pub fuel_capacity: Option<FuelCapacity>,
    
    /// Backup power systems
    pub backup_systems: Vec<BackupPowerSystem>,
    
    /// Current operational status
    pub status: PowerStatus,
    
    /// Efficiency rating (0.0 to 1.0)
    pub efficiency: f64,
    
    /// Maintenance schedule in hours
    pub maintenance_interval_hours: u32,
    
    /// Hours since last maintenance
    pub hours_since_maintenance: u32,
}

/// Types of power generation systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PowerType {
    /// Nuclear reactor power
    NuclearReactor(ReactorType),
    
    /// Diesel generator power
    DieselGenerator(u32), // Number of generators
    
    /// Fuel cell power
    FuelCell(FuelCellType),
    
    /// Battery power
    Battery(BatteryType),
    
    /// Hybrid power system
    Hybrid(Vec<PowerType>),
    
    /// Other power type
    Other(String),
}

/// Nuclear reactor types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum ReactorType {
    /// Pressurized Water Reactor
    PWR,
    
    /// Boiling Water Reactor
    BWR,
    
    /// Liquid Metal Fast Breeder Reactor
    LMFBR,
    
    /// Small Modular Reactor
    SMR,
    
    /// Custom reactor type
    Custom(String),
}

/// Fuel cell types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum FuelCellType {
    /// Proton Exchange Membrane
    PEM,
    
    /// Solid Oxide Fuel Cell
    SOFC,
    
    /// Molten Carbonate Fuel Cell
    MCFC,
    
    /// Alkaline Fuel Cell
    AFC,
    
    /// Custom fuel cell type
    Custom(String),
}

/// Battery types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum BatteryType {
    /// Lithium-ion battery
    LithiumIon,
    
    /// Lead-acid battery
    LeadAcid,
    
    /// Nickel-metal hydride
    NiMH,
    
    /// Silver-zinc battery
    SilverZinc,
    
    /// Custom battery type
    Custom(String),
}

/// Fuel capacity information
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FuelCapacity {
    /// Total fuel capacity in liters
    pub total_liters: f64,
    
    /// Current fuel level in liters
    pub current_liters: f64,
    
    /// Fuel type
    pub fuel_type: FuelType,
    
    /// Consumption rate in liters per hour at full power
    pub consumption_rate_lph: f64,
}

/// Types of fuel
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Display, EnumString)]
pub enum FuelType {
    /// Diesel fuel
    Diesel,
    
    /// Nuclear fuel (enriched uranium)
    Nuclear,
    
    /// Hydrogen for fuel cells
    Hydrogen,
    
    /// Methanol
    Methanol,
    
    /// Custom fuel type
    Custom(String),
}

/// Backup power systems
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackupPowerSystem {
    /// Name/description of backup system
    pub name: String,
    
    /// Power type of backup system
    pub power_type: PowerType,
    
    /// Capacity in kilowatts
    pub capacity_kw: f64,
    
    /// Activation time in seconds
    pub activation_time_seconds: f64,
    
    /// Runtime in hours
    pub runtime_hours: f64,
    
    /// Current status
    pub status: PowerStatus,
}

/// Power system operational status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Display, EnumString)]
pub enum PowerStatus {
    /// System is operational
    Operational,
    
    /// System is starting up
    StartingUp,
    
    /// System is shutting down
    ShuttingDown,
    
    /// System is offline for maintenance
    Maintenance,
    
    /// System has failed
    Failed,
    
    /// System is in emergency mode
    Emergency,
}

impl PowerPlant {
    /// Create a new nuclear power plant
    pub fn nuclear(reactor_type: ReactorType, capacity_kw: f64) -> Self {
        Self {
            power_type: PowerType::NuclearReactor(reactor_type),
            capacity_kw,
            generation_rate_kw: 0.0,
            fuel_capacity: None, // Nuclear fuel is long-lasting
            backup_systems: Vec::new(),
            status: PowerStatus::Operational,
            efficiency: 0.33, // Typical nuclear efficiency
            maintenance_interval_hours: 8760, // Annual maintenance
            hours_since_maintenance: 0,
        }
    }
    
    /// Create a new diesel-electric power plant
    pub fn diesel_electric(num_generators: u32, capacity_kw: f64, fuel_capacity_liters: f64) -> Self {
        Self {
            power_type: PowerType::DieselGenerator(num_generators),
            capacity_kw,
            generation_rate_kw: 0.0,
            fuel_capacity: Some(FuelCapacity {
                total_liters: fuel_capacity_liters,
                current_liters: fuel_capacity_liters,
                fuel_type: FuelType::Diesel,
                consumption_rate_lph: capacity_kw * 0.25, // Approximate consumption
            }),
            backup_systems: Vec::new(),
            status: PowerStatus::Operational,
            efficiency: 0.45, // Typical diesel efficiency
            maintenance_interval_hours: 500, // Regular maintenance
            hours_since_maintenance: 0,
        }
    }
    
    /// Create a new battery power system
    pub fn battery(battery_type: BatteryType, capacity_kw: f64) -> Self {
        Self {
            power_type: PowerType::Battery(battery_type),
            capacity_kw,
            generation_rate_kw: 0.0,
            fuel_capacity: None,
            backup_systems: Vec::new(),
            status: PowerStatus::Operational,
            efficiency: 0.95, // High battery efficiency
            maintenance_interval_hours: 2000, // Battery maintenance
            hours_since_maintenance: 0,
        }
    }
    
    /// Get current power output as percentage of capacity
    pub fn power_output_percentage(&self) -> f64 {
        if self.capacity_kw > 0.0 {
            (self.generation_rate_kw / self.capacity_kw) * 100.0
        } else {
            0.0
        }
    }
    
    /// Check if maintenance is needed
    pub fn needs_maintenance(&self) -> bool {
        self.hours_since_maintenance >= self.maintenance_interval_hours
    }
    
    /// Get remaining fuel percentage (if applicable)
    pub fn fuel_percentage(&self) -> Option<f64> {
        self.fuel_capacity.as_ref().map(|fuel| {
            (fuel.current_liters / fuel.total_liters) * 100.0
        })
    }
    
    /// Calculate remaining runtime based on current fuel and power output
    pub fn remaining_runtime_hours(&self) -> Option<f64> {
        self.fuel_capacity.as_ref().map(|fuel| {
            if self.generation_rate_kw > 0.0 {
                let consumption_rate = fuel.consumption_rate_lph * (self.generation_rate_kw / self.capacity_kw);
                fuel.current_liters / consumption_rate
            } else {
                f64::INFINITY
            }
        })
    }
}

impl Default for PowerPlant {
    fn default() -> Self {
        Self::diesel_electric(2, 1000.0, 5000.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_nuclear_power_plant() {
        let nuclear = PowerPlant::nuclear(ReactorType::PWR, 150000.0);
        assert_eq!(nuclear.capacity_kw, 150000.0);
        assert_eq!(nuclear.efficiency, 0.33);
        assert!(nuclear.fuel_capacity.is_none());
    }
    
    #[test]
    fn test_diesel_power_plant() {
        let diesel = PowerPlant::diesel_electric(4, 8000.0, 20000.0);
        assert_eq!(diesel.capacity_kw, 8000.0);
        assert!(diesel.fuel_capacity.is_some());
        assert_eq!(diesel.fuel_percentage(), Some(100.0));
    }
    
    #[test]
    fn test_power_calculations() {
        let mut power_plant = PowerPlant::diesel_electric(2, 1000.0, 5000.0);
        power_plant.generation_rate_kw = 500.0;
        
        assert_eq!(power_plant.power_output_percentage(), 50.0);
        assert!(power_plant.remaining_runtime_hours().is_some());
    }
}
