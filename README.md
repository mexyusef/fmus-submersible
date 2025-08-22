# FMUS - Military Vessel Simulation Library

A Rust library for modeling, simulating, and managing military vessels, including submarines, surface ships, and unmanned underwater vehicles.

[![Crates.io](https://img.shields.io/crates/v/fmus-submersible.svg)](https://crates.io/crates/fmus-submersible)
[![Documentation](https://docs.rs/fmus-submersible/badge.svg)](https://docs.rs/fmus-submersible)
[![License](https://img.shields.io/crates/l/fmus-submersible.svg)](LICENSE)

## Features

- **Vessel Modeling**: Detailed models for submarines (SSNs, SSKs, SSBNs), surface ships (carriers, destroyers, frigates, cruisers), and unmanned vehicles
- **Realistic Physics**: Advanced physics simulation for buoyancy, hydrodynamics, and acoustic propagation
- **Systems Simulation**: Propulsion, power, sensors, weapons, communications, and life support systems
- **Tactical Scenarios**: Create and simulate tactical engagements and missions
- **Data Catalogs**: Predefined catalogs of real-world vessels, weapons, and sensors
- **Visualization**: Tools for visualizing vessels and simulation results

## Quick Start

```rust
use fmus_submersible::prelude::*;

fn main() {
    // Create a nuclear attack submarine (SSN)
    let virginia = Submarine::ssn("Virginia", Country::UnitedStates, "Virginia");
    
    // Create a guided missile destroyer (DDG)
    let arleigh_burke = Ship::destroyer("Arleigh Burke", Country::UnitedStates, "Arleigh Burke");
    
    // Display information about the vessels
    println!("Submarine: {} ({})", virginia.full_name(), virginia.type_name());
    println!("Max Speed: {} knots", virginia.max_submerged_speed());
    println!("Max Depth: {} meters", virginia.max_depth().unwrap_or(0));
    
    println!("Ship: {} ({})", arleigh_burke.full_name(), arleigh_burke.type_name());
    println!("Displacement: {} tons", arleigh_burke.vessel.displacement_tons);
    println!("Missile Cells: {}", arleigh_burke.missile_cells);
}
```

## Examples

Run the vessel comparison example:

```
cargo run --example vessel_comparison
```

## Modules

- **vessel**: Base vessel types and implementations (submarines, ships)
- **systems**: Vessel systems (propulsion, power, weapons, etc.)
- **physics**: Physical models (position, orientation, buoyancy, etc.)
- **data**: Reference data (countries, locations, etc.)
- **simulation**: Simulation capabilities
- **tactics**: Tactical operations and mission planning
- **catalogs**: Catalogs of real-world vessels and equipment
- **visualization**: Visualization tools for vessels and simulations

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Documentation

Comprehensive documentation is available at [docs.rs/fmus-submersible](https://docs.rs/fmus-submersible).

## Examples

The repository includes various examples demonstrating different aspects of the library:

- Basic vessel creation and management
- Submarine patrol missions
- UUV swarm operations
- Anti-submarine warfare simulations
- Custom vessel creation

Run examples with:

```bash
cargo run --example submarine_patrol
```

## Features

The library includes several feature flags:

- `physics` - Enable physics simulation (enabled by default)
- `simulation` - Enable simulation capabilities (enabled by default)
- `async` - Enable async support for long-running simulations
- `visualization` - Enable visualization tools for rendering sonar displays and tactical maps
- `full` - Enable all features

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.
