//! # FMUS - Subsea Military Vessel Simulation Library
//!
//! A Rust library for modeling, simulating, and managing underwater military
//! vessels, including submarines, unmanned underwater vehicles, and more.
//!
//! ## Features
//!
//! - **Vessel Modeling**: Comprehensive models for submarines, surface ships, and UUVs
//! - **Realistic Physics**: Advanced physics simulation for buoyancy, hydrodynamics, and acoustics
//! - **Tactical Scenarios**: Create and simulate tactical engagements
//! - **Data Catalogs**: Predefined catalogs of real-world vessels, weapons, and sensors
//! - **Visualization**: Tools for visualizing vessels and simulation results
//!
//! ## Example
//!
//! ```rust
//! use fmus_submersible::prelude::*;
//!
//! // Create a submarine
//! let virginia = Submarine::ssn("Virginia", Country::UnitedStates, "Virginia");
//!
//! // Create a surface ship
//! let arleigh_burke = Ship::destroyer("Arleigh Burke", Country::UnitedStates, "Arleigh Burke");
//! 
//! // Display information about the vessels
//! println!("Submarine: {}", virginia.full_name());
//! println!("Ship: {}", arleigh_burke.full_name());
//! ```

#![warn(missing_docs)]
#![warn(rustdoc::missing_doc_code_examples)]

// use std::sync::Arc; // Unused for now

/// Re-exports of commonly used types and functions
pub mod prelude;

/// Core vessel types and traits
pub mod vessel;

/// System components for vessels
pub mod systems;

/// Physics simulation and models
#[cfg(feature = "physics")]
pub mod physics;

/// Simulation framework and environment
#[cfg(feature = "simulation")]
pub mod simulation;

/// Tactical operations and mission planning
#[cfg(feature = "simulation")]
pub mod tactics;

/// Data models and constants
pub mod data;

/// Pre-defined vessel catalogs by country
pub mod catalogs;

/// Visualization tools and displays
#[cfg(feature = "visualization")]
pub mod visualization;

/// Utility functions and helpers
pub mod utils;
pub mod visualization;

// Feature-gated modules
#[cfg(feature = "wasm")]
pub mod wasm;

// Re-export common types for convenience
pub use vessel::{Vessel, VesselType, Submarine, Ship};
pub use systems::propulsion::PropulsionSystem;
pub use physics::Position3D;

// Version information
/// Current crate version
pub const VERSION: &str = env!("CARGO_PKG_VERSION"); 