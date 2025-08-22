//! Simulation framework and environment for underwater vessels.
//!
//! This module provides the core simulation engine, environment modeling,
//! and scenario management for underwater vessel simulations.

use serde::{Serialize, Deserialize};
use std::time::Duration;
use std::collections::HashMap;
use uuid::Uuid;

/// Environment modeling
pub mod environment;

/// Detection and sensor simulation
pub mod detection;

/// Combat simulation
pub mod combat;

/// Damage modeling
pub mod damage;

/// Mission planning and execution
pub mod mission;

/// Main simulation engine
#[derive(Debug, Clone)]
pub struct Simulation {
    /// Simulation configuration
    pub config: SimulationConfig,
    
    /// Current simulation time
    pub current_time: Duration,
    
    /// Time step for simulation updates
    pub time_step: Duration,
    
    /// Simulation environment
    pub environment: environment::Environment,
    
    /// All vessels in the simulation
    pub vessels: HashMap<Uuid, crate::vessel::Vessel>,
    
    /// Simulation state
    pub state: SimulationState,
    
    /// Event log
    pub events: Vec<SimulationEvent>,
}

/// Simulation configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationConfig {
    /// Maximum simulation duration
    pub max_duration: Duration,
    
    /// Time step for updates
    pub time_step: Duration,
    
    /// Real-time factor (1.0 = real-time, >1.0 = faster than real-time)
    pub real_time_factor: f64,
    
    /// Enable physics simulation
    pub enable_physics: bool,
    
    /// Enable acoustic simulation
    pub enable_acoustics: bool,
    
    /// Enable thermal simulation
    pub enable_thermal: bool,
    
    /// Random seed for reproducible simulations
    pub random_seed: Option<u64>,
}

/// Simulation state
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SimulationState {
    /// Simulation is not started
    NotStarted,
    
    /// Simulation is running
    Running,
    
    /// Simulation is paused
    Paused,
    
    /// Simulation has completed
    Completed,
    
    /// Simulation has been stopped
    Stopped,
    
    /// Simulation has encountered an error
    Error(String),
}

/// Simulation event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationEvent {
    /// Event timestamp
    pub timestamp: Duration,
    
    /// Event type
    pub event_type: EventType,
    
    /// Event description
    pub description: String,
    
    /// Involved entities
    pub entities: Vec<Uuid>,
}

/// Types of simulation events
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EventType {
    /// Vessel detection event
    Detection,
    
    /// Weapon launch event
    WeaponLaunch,
    
    /// Weapon impact event
    WeaponImpact,
    
    /// Vessel damage event
    Damage,
    
    /// Communication event
    Communication,
    
    /// Navigation event
    Navigation,
    
    /// System failure event
    SystemFailure,
    
    /// Mission event
    Mission,
    
    /// Custom event
    Custom(String),
}

/// Simulation builder for easy configuration
#[derive(Debug, Clone)]
pub struct SimulationBuilder {
    config: SimulationConfig,
    environment: Option<environment::Environment>,
}

impl Simulation {
    /// Create a new simulation with default configuration
    pub fn new() -> Self {
        Self {
            config: SimulationConfig::default(),
            current_time: Duration::from_secs(0),
            time_step: Duration::from_secs(1),
            environment: environment::Environment::default(),
            vessels: HashMap::new(),
            state: SimulationState::NotStarted,
            events: Vec::new(),
        }
    }
    
    /// Create a simulation builder
    pub fn builder() -> SimulationBuilder {
        SimulationBuilder::new()
    }
    
    /// Add a vessel to the simulation
    pub fn add_vessel(&mut self, vessel: crate::vessel::Vessel) -> Uuid {
        let id = vessel.id;
        self.vessels.insert(id, vessel);
        id
    }
    
    /// Remove a vessel from the simulation
    pub fn remove_vessel(&mut self, id: Uuid) -> Option<crate::vessel::Vessel> {
        self.vessels.remove(&id)
    }
    
    /// Get a vessel by ID
    pub fn get_vessel(&self, id: Uuid) -> Option<&crate::vessel::Vessel> {
        self.vessels.get(&id)
    }
    
    /// Get a mutable reference to a vessel by ID
    pub fn get_vessel_mut(&mut self, id: Uuid) -> Option<&mut crate::vessel::Vessel> {
        self.vessels.get_mut(&id)
    }
    
    /// Start the simulation
    pub fn start(&mut self) {
        if self.state == SimulationState::NotStarted {
            self.state = SimulationState::Running;
            self.log_event(EventType::Custom("Simulation Started".to_string()), 
                          "Simulation has been started".to_string(), vec![]);
        }
    }
    
    /// Pause the simulation
    pub fn pause(&mut self) {
        if self.state == SimulationState::Running {
            self.state = SimulationState::Paused;
            self.log_event(EventType::Custom("Simulation Paused".to_string()), 
                          "Simulation has been paused".to_string(), vec![]);
        }
    }
    
    /// Resume the simulation
    pub fn resume(&mut self) {
        if self.state == SimulationState::Paused {
            self.state = SimulationState::Running;
            self.log_event(EventType::Custom("Simulation Resumed".to_string()), 
                          "Simulation has been resumed".to_string(), vec![]);
        }
    }
    
    /// Stop the simulation
    pub fn stop(&mut self) {
        if matches!(self.state, SimulationState::Running | SimulationState::Paused) {
            self.state = SimulationState::Stopped;
            self.log_event(EventType::Custom("Simulation Stopped".to_string()), 
                          "Simulation has been stopped".to_string(), vec![]);
        }
    }
    
    /// Step the simulation forward by one time step
    pub fn step(&mut self) {
        if self.state != SimulationState::Running {
            return;
        }
        
        // Update simulation time
        self.current_time += self.time_step;
        
        // Update environment
        self.environment.update(self.time_step);
        
        // Update all vessels
        // Update vessels without borrowing self
        for vessel in self.vessels.values_mut() {
            // Simple vessel update without calling self methods
            vessel.position.x += vessel.velocity.x * self.time_step.as_secs_f64();
            vessel.position.y += vessel.velocity.y * self.time_step.as_secs_f64();
            vessel.position.z += vessel.velocity.z * self.time_step.as_secs_f64();
        }
        
        // Process detections
        self.process_detections();
        
        // Process combat
        self.process_combat();
        
        // Check for simulation completion
        if self.current_time >= self.config.max_duration {
            self.state = SimulationState::Completed;
            self.log_event(EventType::Custom("Simulation Completed".to_string()), 
                          "Simulation has completed".to_string(), vec![]);
        }
    }
    
    /// Run the simulation for a specified duration
    pub fn run(&mut self, duration: Duration) {
        self.start();
        
        let end_time = self.current_time + duration;
        while self.current_time < end_time && self.state == SimulationState::Running {
            self.step();
        }
    }
    
    /// Update a single vessel
    fn update_vessel(&mut self, vessel: &mut crate::vessel::Vessel) {
        // Update vessel physics
        if self.config.enable_physics {
            // Apply physics updates (simplified)
            // This would integrate with the physics module
        }
        
        // Update vessel systems
        // This would update propulsion, sensors, weapons, etc.
    }
    
    /// Process detection between vessels
    fn process_detections(&mut self) {
        // Simplified detection processing
        // This would use the detection module to calculate
        // sensor detections between vessels
    }
    
    /// Process combat interactions
    fn process_combat(&mut self) {
        // Simplified combat processing
        // This would use the combat module to handle
        // weapon launches, impacts, and damage
    }
    
    /// Log a simulation event
    pub fn log_event(&mut self, event_type: EventType, description: String, entities: Vec<Uuid>) {
        let event = SimulationEvent {
            timestamp: self.current_time,
            event_type,
            description,
            entities,
        };
        self.events.push(event);
    }
    
    /// Get all events of a specific type
    pub fn get_events_by_type(&self, event_type: &EventType) -> Vec<&SimulationEvent> {
        self.events.iter()
            .filter(|event| std::mem::discriminant(&event.event_type) == std::mem::discriminant(event_type))
            .collect()
    }
    
    /// Get events involving a specific entity
    pub fn get_events_by_entity(&self, entity_id: Uuid) -> Vec<&SimulationEvent> {
        self.events.iter()
            .filter(|event| event.entities.contains(&entity_id))
            .collect()
    }
}

impl SimulationBuilder {
    /// Create a new simulation builder
    pub fn new() -> Self {
        Self {
            config: SimulationConfig::default(),
            environment: None,
        }
    }
    
    /// Set the maximum simulation duration
    pub fn max_duration(mut self, duration: Duration) -> Self {
        self.config.max_duration = duration;
        self
    }
    
    /// Set the simulation time step
    pub fn time_step(mut self, time_step: Duration) -> Self {
        self.config.time_step = time_step;
        self
    }
    
    /// Set the real-time factor
    pub fn real_time_factor(mut self, factor: f64) -> Self {
        self.config.real_time_factor = factor;
        self
    }
    
    /// Enable or disable physics simulation
    pub fn enable_physics(mut self, enable: bool) -> Self {
        self.config.enable_physics = enable;
        self
    }
    
    /// Enable or disable acoustic simulation
    pub fn enable_acoustics(mut self, enable: bool) -> Self {
        self.config.enable_acoustics = enable;
        self
    }
    
    /// Enable or disable thermal simulation
    pub fn enable_thermal(mut self, enable: bool) -> Self {
        self.config.enable_thermal = enable;
        self
    }
    
    /// Set the random seed
    pub fn random_seed(mut self, seed: u64) -> Self {
        self.config.random_seed = Some(seed);
        self
    }
    
    /// Set the environment
    pub fn environment(mut self, environment: environment::Environment) -> Self {
        self.environment = Some(environment);
        self
    }
    
    /// Build the simulation
    pub fn build(self) -> Simulation {
        let time_step = self.config.time_step;
        Simulation {
            config: self.config,
            current_time: Duration::from_secs(0),
            time_step,
            environment: self.environment.unwrap_or_default(),
            vessels: HashMap::new(),
            state: SimulationState::NotStarted,
            events: Vec::new(),
        }
    }
}

impl Default for SimulationConfig {
    fn default() -> Self {
        Self {
            max_duration: Duration::from_secs(3600), // 1 hour
            time_step: Duration::from_secs(1),
            real_time_factor: 1.0,
            enable_physics: true,
            enable_acoustics: true,
            enable_thermal: false,
            random_seed: None,
        }
    }
}

impl Default for Simulation {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_simulation_creation() {
        let sim = Simulation::new();
        assert_eq!(sim.state, SimulationState::NotStarted);
        assert_eq!(sim.current_time, Duration::from_secs(0));
    }
    
    #[test]
    fn test_simulation_builder() {
        let sim = Simulation::builder()
            .max_duration(Duration::from_secs(1800))
            .time_step(Duration::from_millis(500))
            .real_time_factor(2.0)
            .enable_physics(true)
            .build();
        
        assert_eq!(sim.config.max_duration, Duration::from_secs(1800));
        assert_eq!(sim.config.time_step, Duration::from_millis(500));
        assert_eq!(sim.config.real_time_factor, 2.0);
        assert!(sim.config.enable_physics);
    }
    
    #[test]
    fn test_simulation_state_transitions() {
        let mut sim = Simulation::new();
        
        assert_eq!(sim.state, SimulationState::NotStarted);
        
        sim.start();
        assert_eq!(sim.state, SimulationState::Running);
        
        sim.pause();
        assert_eq!(sim.state, SimulationState::Paused);
        
        sim.resume();
        assert_eq!(sim.state, SimulationState::Running);
        
        sim.stop();
        assert_eq!(sim.state, SimulationState::Stopped);
    }
    
    #[test]
    fn test_event_logging() {
        let mut sim = Simulation::new();
        
        sim.log_event(
            EventType::Detection,
            "Test detection event".to_string(),
            vec![Uuid::new_v4()],
        );
        
        assert_eq!(sim.events.len(), 1);
        assert!(matches!(sim.events[0].event_type, EventType::Detection));
    }
}
