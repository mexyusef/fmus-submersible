//! Propulsion systems for underwater vessels.
//!
//! This module defines the various propulsion systems used by underwater vessels,
//! including nuclear, diesel-electric, and air-independent propulsion.

use serde::{Serialize, Deserialize};
use strum_macros::{Display, EnumString};

/// Types of propulsion systems
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, Display, EnumString)]
pub enum PropulsionType {
    /// Nuclear propulsion (PWR, etc.)
    Nuclear,
    
    /// Diesel-electric propulsion
    DieselElectric,
    
    /// Air-independent propulsion (fuel cells, Stirling engines, etc.)
    AirIndependent,
    
    /// Pure battery-electric propulsion
    BatteryElectric,
    
    /// Hybrid propulsion combining multiple types
    Hybrid(Vec<PropulsionType>),
    
    /// Other propulsion type
    Other(String),
}

/// Models for engines
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Engine {
    /// Engine name/model
    pub name: String,
    
    /// Maximum power output in kilowatts
    pub max_power_kw: f64,
    
    /// Specific fuel consumption (g/kWh for combustion engines)
    pub specific_fuel_consumption: Option<f64>,
    
    /// Current power output as fraction of maximum (0.0 to 1.0)
    pub current_power_level: f64,
    
    /// Engine status
    pub status: EngineStatus,
}

/// Engine operational status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Display)]
pub enum EngineStatus {
    /// Engine is off
    Off,
    
    /// Engine is starting up
    Starting,
    
    /// Engine is running
    Running,
    
    /// Engine is shutting down
    ShuttingDown,
    
    /// Engine is in maintenance mode
    Maintenance,
    
    /// Engine has failed
    Failed,
}

impl Engine {
    /// Create a new engine
    pub fn new(name: impl Into<String>, max_power_kw: f64) -> Self {
        Self {
            name: name.into(),
            max_power_kw,
            specific_fuel_consumption: None,
            current_power_level: 0.0,
            status: EngineStatus::Off,
        }
    }
    
    /// Calculate current power output
    pub fn current_power_output(&self) -> f64 {
        if self.status == EngineStatus::Running {
            self.max_power_kw * self.current_power_level
        } else {
            0.0
        }
    }
    
    /// Start the engine
    pub fn start(&mut self) -> Result<(), &'static str> {
        match self.status {
            EngineStatus::Off => {
                self.status = EngineStatus::Starting;
                Ok(())
            }
            EngineStatus::Failed => Err("Cannot start failed engine"),
            EngineStatus::Maintenance => Err("Cannot start engine in maintenance"),
            _ => Err("Engine is already running or starting"),
        }
    }
    
    /// Stop the engine
    pub fn stop(&mut self) -> Result<(), &'static str> {
        match self.status {
            EngineStatus::Running | EngineStatus::Starting => {
                self.status = EngineStatus::ShuttingDown;
                self.current_power_level = 0.0;
                Ok(())
            }
            EngineStatus::Off => Err("Engine is already off"),
            EngineStatus::ShuttingDown => Err("Engine is already shutting down"),
            _ => Err("Cannot stop engine in current state"),
        }
    }
    
    /// Set power level (0.0 to 1.0)
    pub fn set_power_level(&mut self, level: f64) -> Result<(), &'static str> {
        if self.status != EngineStatus::Running {
            return Err("Engine is not running");
        }
        
        let clamped_level = level.max(0.0).min(1.0);
        self.current_power_level = clamped_level;
        Ok(())
    }
    
    /// Update engine state, e.g. for simulation tick
    pub fn update(&mut self, elapsed_seconds: f64) {
        match self.status {
            EngineStatus::Starting => {
                // Simulate engine startup time (10 seconds)
                if elapsed_seconds >= 10.0 {
                    self.status = EngineStatus::Running;
                    self.current_power_level = 0.1; // Idle power
                }
            }
            EngineStatus::ShuttingDown => {
                // Simulate engine shutdown time (5 seconds)
                if elapsed_seconds >= 5.0 {
                    self.status = EngineStatus::Off;
                    self.current_power_level = 0.0;
                }
            }
            _ => {} // No change for other states
        }
    }
}

/// Models for thrusters (propellers, water jets, etc.)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Thruster {
    /// Thruster name/description
    pub name: String,
    
    /// Maximum thrust in kilonewtons
    pub max_thrust_kn: f64,
    
    /// Thruster location on vessel
    pub location: ThrusterLocation,
    
    /// Current thrust level (-1.0 to 1.0, negative is reverse)
    pub current_thrust_level: f64,
    
    /// Power consumption at max thrust (kW)
    pub power_consumption_kw: f64,
}

/// Thruster locations on vessel
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Display)]
pub enum ThrusterLocation {
    /// Main propulsion thruster at stern
    Main,
    
    /// Bow thruster
    Bow,
    
    /// Stern thruster
    Stern,
    
    /// Vertical thruster
    Vertical,
    
    /// Port (left) side thruster
    Port,
    
    /// Starboard (right) side thruster
    Starboard,
    
    /// Other location
    Other,
}

impl Thruster {
    /// Create a new thruster
    pub fn new(name: impl Into<String>, max_thrust_kn: f64, location: ThrusterLocation, power_consumption_kw: f64) -> Self {
        Self {
            name: name.into(),
            max_thrust_kn,
            location,
            current_thrust_level: 0.0,
            power_consumption_kw,
        }
    }
    
    /// Get current thrust output in kilonewtons
    pub fn current_thrust(&self) -> f64 {
        self.max_thrust_kn * self.current_thrust_level
    }
    
    /// Get current power consumption in kilowatts
    pub fn current_power_consumption(&self) -> f64 {
        // Power consumption increases approximately with the cube of thrust
        self.power_consumption_kw * self.current_thrust_level.abs().powi(3)
    }
    
    /// Set thrust level (-1.0 to 1.0)
    pub fn set_thrust_level(&mut self, level: f64) {
        self.current_thrust_level = level.max(-1.0).min(1.0);
    }
}

/// Efficiency curve for propulsion
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EfficiencyCurve {
    /// Power levels (0.0 to 1.0)
    pub power_levels: Vec<f64>,
    
    /// Efficiency at each power level (0.0 to 1.0)
    pub efficiencies: Vec<f64>,
}

impl EfficiencyCurve {
    /// Create a new efficiency curve from power levels and efficiencies
    pub fn new(power_levels: Vec<f64>, efficiencies: Vec<f64>) -> Result<Self, &'static str> {
        if power_levels.len() != efficiencies.len() {
            return Err("Power levels and efficiencies must have the same length");
        }
        
        if power_levels.is_empty() {
            return Err("Power levels cannot be empty");
        }
        
        Ok(Self {
            power_levels,
            efficiencies,
        })
    }
    
    /// Get the efficiency at a specific power level
    pub fn efficiency_at(&self, power_level: f64) -> f64 {
        // Handle edge cases
        if power_level <= self.power_levels[0] {
            return self.efficiencies[0];
        }
        
        if power_level >= self.power_levels[self.power_levels.len() - 1] {
            return self.efficiencies[self.efficiencies.len() - 1];
        }
        
        // Find the surrounding points and interpolate
        for i in 1..self.power_levels.len() {
            if power_level <= self.power_levels[i] {
                let t = (power_level - self.power_levels[i-1]) / (self.power_levels[i] - self.power_levels[i-1]);
                return self.efficiencies[i-1] + t * (self.efficiencies[i] - self.efficiencies[i-1]);
            }
        }
        
        // Should never reach here
        self.efficiencies[self.efficiencies.len() - 1]
    }
    
    /// Create a default efficiency curve for diesel engines
    pub fn default_diesel() -> Self {
        Self {
            power_levels: vec![0.0, 0.2, 0.4, 0.6, 0.8, 1.0],
            efficiencies: vec![0.1, 0.3, 0.5, 0.7, 0.6, 0.5],
        }
    }
    
    /// Create a default efficiency curve for electric motors
    pub fn default_electric() -> Self {
        Self {
            power_levels: vec![0.0, 0.2, 0.4, 0.6, 0.8, 1.0],
            efficiencies: vec![0.5, 0.8, 0.9, 0.95, 0.9, 0.85],
        }
    }
}

/// Power specification
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Power {
    /// Power in kilowatts
    pub kilowatts: f64,
}

impl Power {
    /// Create a new power specification in kilowatts
    pub fn kilowatts(kw: f64) -> Self {
        Self { kilowatts: kw }
    }
    
    /// Create a new power specification in megawatts
    pub fn megawatts(mw: f64) -> Self {
        Self { kilowatts: mw * 1000.0 }
    }
    
    /// Convert to horsepower
    pub fn to_horsepower(&self) -> f64 {
        self.kilowatts * 1.34102
    }
}

impl std::ops::Add for Power {
    type Output = Self;
    
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            kilowatts: self.kilowatts + rhs.kilowatts,
        }
    }
}

impl std::ops::Sub for Power {
    type Output = Self;
    
    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            kilowatts: self.kilowatts - rhs.kilowatts,
        }
    }
}

impl std::ops::Mul<f64> for Power {
    type Output = Self;
    
    fn mul(self, rhs: f64) -> Self::Output {
        Self {
            kilowatts: self.kilowatts * rhs,
        }
    }
}

/// Propulsion system for a vessel
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropulsionSystem {
    /// Type of propulsion system
    pub propulsion_type: PropulsionType,
    
    /// Engines in the propulsion system
    pub engines: Vec<Engine>,
    
    /// Thrusters (propellers, water jets, etc.)
    pub thrusters: Vec<Thruster>,
    
    /// Maximum power output
    pub max_power_output: Power,
    
    /// Efficiency curve
    pub efficiency_curve: EfficiencyCurve,
}

impl PropulsionSystem {
    /// Create a new propulsion system
    pub fn new(propulsion_type: PropulsionType) -> Self {
        let efficiency_curve = match propulsion_type {
            PropulsionType::DieselElectric => EfficiencyCurve::default_diesel(),
            PropulsionType::BatteryElectric => EfficiencyCurve::default_electric(),
            _ => EfficiencyCurve::default_electric(),
        };
        
        Self {
            propulsion_type,
            engines: Vec::new(),
            thrusters: Vec::new(),
            max_power_output: Power::kilowatts(0.0),
            efficiency_curve,
        }
    }
    
    /// Add an engine to the propulsion system
    pub fn add_engine(&mut self, engine: Engine) {
        self.max_power_output = Power::kilowatts(
            self.max_power_output.kilowatts + engine.max_power_kw
        );
        self.engines.push(engine);
    }
    
    /// Add a thruster to the propulsion system
    pub fn add_thruster(&mut self, thruster: Thruster) {
        self.thrusters.push(thruster);
    }
    
    /// Get the current power output of all engines
    pub fn current_power_output(&self) -> Power {
        let mut total_power = 0.0;
        for engine in &self.engines {
            total_power += engine.current_power_output();
        }
        Power::kilowatts(total_power)
    }
    
    /// Get the current power consumption of all thrusters
    pub fn current_thruster_power_consumption(&self) -> Power {
        let mut total_power = 0.0;
        for thruster in &self.thrusters {
            total_power += thruster.current_power_consumption();
        }
        Power::kilowatts(total_power)
    }
    
    /// Calculate the net force vector produced by all thrusters
    pub fn net_thrust_vector(&self) -> (f64, f64, f64) {
        let mut x = 0.0; // Forward/backward
        let mut y = 0.0; // Left/right
        let mut z = 0.0; // Up/down
        
        for thruster in &self.thrusters {
            let thrust = thruster.current_thrust();
            match thruster.location {
                ThrusterLocation::Main => x += thrust,
                ThrusterLocation::Bow => y += thrust,
                ThrusterLocation::Stern => y -= thrust,
                ThrusterLocation::Vertical => z += thrust,
                ThrusterLocation::Port => y += thrust,
                ThrusterLocation::Starboard => y -= thrust,
                ThrusterLocation::Other => {}
            }
        }
        
        (x, y, z)
    }
    
    /// Set all main propulsion thrusters to a specific level
    pub fn set_main_thrust(&mut self, level: f64) {
        for thruster in &mut self.thrusters {
            if thruster.location == ThrusterLocation::Main {
                thruster.set_thrust_level(level);
            }
        }
    }
    
    /// Start all engines
    pub fn start_all_engines(&mut self) -> Result<(), &'static str> {
        for engine in &mut self.engines {
            if let Err(e) = engine.start() {
                return Err(e);
            }
        }
        Ok(())
    }
    
    /// Stop all engines
    pub fn stop_all_engines(&mut self) -> Result<(), &'static str> {
        for engine in &mut self.engines {
            if let Err(e) = engine.stop() {
                return Err(e);
            }
        }
        Ok(())
    }
    
    /// Update engine states for simulation
    pub fn update(&mut self, elapsed_seconds: f64) {
        for engine in &mut self.engines {
            engine.update(elapsed_seconds);
        }
    }
}

impl Default for PropulsionSystem {
    fn default() -> Self {
        let mut system = Self::new(PropulsionType::DieselElectric);
        
        // Add a default diesel engine
        let engine = Engine::new("Diesel Generator", 2000.0);
        system.add_engine(engine);
        
        // Add a default main thruster
        let thruster = Thruster::new("Main Propeller", 100.0, ThrusterLocation::Main, 1800.0);
        system.add_thruster(thruster);
        
        system
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_engine_power() {
        let mut engine = Engine::new("Test Engine", 1000.0);
        
        // Engine should start off
        assert_eq!(engine.status, EngineStatus::Off);
        assert_eq!(engine.current_power_output(), 0.0);
        
        // Start the engine
        engine.start().unwrap();
        assert_eq!(engine.status, EngineStatus::Starting);
        
        // Update to simulate passage of time
        engine.update(15.0); // More than the 10 second startup time
        assert_eq!(engine.status, EngineStatus::Running);
        
        // Set power level
        engine.set_power_level(0.5).unwrap();
        assert_eq!(engine.current_power_level, 0.5);
        assert_eq!(engine.current_power_output(), 500.0);
        
        // Stop the engine
        engine.stop().unwrap();
        assert_eq!(engine.status, EngineStatus::ShuttingDown);
        
        // Update to simulate shutdown
        engine.update(10.0);
        assert_eq!(engine.status, EngineStatus::Off);
        assert_eq!(engine.current_power_output(), 0.0);
    }
    
    #[test]
    fn test_thruster() {
        let mut thruster = Thruster::new("Main Propeller", 100.0, ThrusterLocation::Main, 90.0);
        
        // Should start at zero thrust
        assert_eq!(thruster.current_thrust_level, 0.0);
        assert_eq!(thruster.current_thrust(), 0.0);
        assert_eq!(thruster.current_power_consumption(), 0.0);
        
        // Set to half thrust
        thruster.set_thrust_level(0.5);
        assert_eq!(thruster.current_thrust_level, 0.5);
        assert_eq!(thruster.current_thrust(), 50.0);
        
        // Power consumption should follow cubic relationship
        assert!((thruster.current_power_consumption() - (90.0 * 0.5f64.powi(3))).abs() < 0.001);
        
        // Test reverse thrust
        thruster.set_thrust_level(-0.5);
        assert_eq!(thruster.current_thrust_level, -0.5);
        assert_eq!(thruster.current_thrust(), -50.0);
        
        // Power consumption should be based on absolute value
        assert!((thruster.current_power_consumption() - (90.0 * 0.5f64.powi(3))).abs() < 0.001);
    }
    
    #[test]
    fn test_efficiency_curve() {
        let curve = EfficiencyCurve::default_electric();
        
        // Test efficiency at known points
        assert_eq!(curve.efficiency_at(0.0), 0.5);
        assert_eq!(curve.efficiency_at(1.0), 0.85);
        
        // Test interpolation
        let efficiency_03 = curve.efficiency_at(0.3);
        assert!(efficiency_03 > curve.efficiency_at(0.2) && efficiency_03 < curve.efficiency_at(0.4));
    }
    
    #[test]
    fn test_propulsion_system() {
        let mut system = PropulsionSystem::default();
        
        // System should have one engine and one thruster
        assert_eq!(system.engines.len(), 1);
        assert_eq!(system.thrusters.len(), 1);
        
        // Start the engine
        system.start_all_engines().unwrap();
        system.update(15.0); // More than startup time
        
        // Set main thrust
        system.set_main_thrust(0.8);
        
        // Check that the thruster was updated
        assert_eq!(system.thrusters[0].current_thrust_level, 0.8);
        
        // Check net thrust vector (should be mostly forward)
        let (x, y, z) = system.net_thrust_vector();
        assert!(x > 0.0);
        assert_eq!(y, 0.0);
        assert_eq!(z, 0.0);
    }
} 