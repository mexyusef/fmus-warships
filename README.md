# FMUS Warships

A Rust library for modeling and simulating modern naval warships and their systems.

## Project Status

⚠️ **Development Status**: This project is currently under active development. The main library has compilation issues that are being resolved. However, a working minimal example is available that demonstrates the core concepts.

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

## Working Example

A fully functional minimal example is available at `examples/minimal_example.rs` that demonstrates:

- Ship creation and management
- Position tracking and movement
- Sensor systems and contact detection
- Health and condition monitoring
- Basic naval operations

### Running the Minimal Example

```bash
# Compile and run the minimal example
rustc examples/minimal_example.rs --edition 2021 -o minimal_example && ./minimal_example

# Run tests for the minimal example
rustc --test examples/minimal_example.rs --edition 2021 -o minimal_example_test && ./minimal_example_test
```

### Example Output

```
FMUS Warships - Minimal Example
===============================

1. Initial Status:
   Ship: USS John S. McCain (DDG-56)
   Position: 35.0000°N, 140.0000°E @ 15.0 kts, heading 0°
   Condition: Readiness: Normal, Alert: Green
   Health: Overall: 100.0%
   Sensor Contacts: 0

2. Setting high readiness...
   Ship: USS John S. McCain (DDG-56)
   Position: 35.0000°N, 140.0000°E @ 15.0 kts, heading 0°
   Condition: Readiness: High, Alert: Yellow
   Health: Overall: 100.0%
   Sensor Contacts: 0

3. Moving to new position...
   Ship: USS John S. McCain (DDG-56)
   Position: 36.0000°N, 141.0000°E @ 20.0 kts, heading 0°
   Condition: Readiness: High, Alert: Yellow
   Health: Overall: 100.0%
   Sensor Contacts: 0

4. Performing sensor scan...
   Detected 2 contacts:
   Contact 1: Contact-001 at 12.5 nm, bearing 45° (Unknown)
   Contact 2: Contact-002 at 8.2 nm, bearing 120° (Merchant)

Minimal example completed successfully!
```

## Planned Features

- **Comprehensive Ship Modeling**: Model various types of warships including destroyers, frigates, cruisers, carriers, submarines, corvettes, and amphibious vessels
- **Detailed Systems**: Realistic modeling of propulsion, sensors, weapons, navigation, and auxiliary systems
- **Real-time Simulation**: Physics-based movement, sensor detection, and system interactions
- **Mission Planning**: Support for complex naval operations and scenarios
- **Performance Analysis**: Built-in metrics and comparison tools
- **Extensible Architecture**: Easy to add new ship classes and systems

## Quick Start

Add this to your `Cargo.toml`:

```toml
[dependencies]
fmus-warships = "1.0.0"
```

### Basic Example

```rust
use fmus_warships::{
    core::warship::Warship,
    types::destroyer::ArleighBurkeClass,
    utils::{units::Speed, geometry::Coordinates},
    state::position::Position,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Create an Arleigh Burke-class destroyer
    let destroyer_class = ArleighBurkeClass::flight_iia();
    let mut destroyer = Warship::new(
        "USS John S. McCain".to_string(),
        "DDG-56".to_string(),
        destroyer_class.into(),
    );

    // Set position and speed
    let position = Position::from_lat_lon(35.0, 140.0);
    destroyer.set_position(position);
    destroyer.set_speed(Speed::knots(20.0))?;

    // Perform sensor scan
    let contacts = destroyer.sensors().scan(
        fmus_warships::systems::sensors::ScanMode::Search
    )?;
    
    println!("Detected {} contacts", contacts.len());
    println!("Ship status: {}", destroyer);

    Ok(())
}
```

## Architecture

The library is organized into several key modules:

### Core (`src/core/`)
- **Warship**: Main warship entity with all systems and state
- **Specifications**: Technical specifications and capabilities
- **Builder**: Fluent API for constructing warships

### Types (`src/types/`)
- **Destroyer**: Destroyer-class implementations
- **Cruiser**: Cruiser-class implementations  
- **Frigate**: Frigate-class implementations
- **Submarine**: Submarine-class implementations
- **Carrier**: Aircraft carrier implementations
- **Amphibious**: Amphibious warfare ship implementations

### Systems (`src/systems/`)
- **Propulsion**: Engine and propulsion systems
- **Sensors**: Detection and tracking systems
- **Weapons**: Offensive and defensive weapons
- **Navigation**: Positioning and navigation systems
- **Communications**: Communication systems

### State (`src/state/`)
- **Position**: Location, speed, and heading
- **Health**: System health and damage status
- **Condition**: Operational readiness and alert levels
- **Telemetry**: Real-time system monitoring
- **Supply**: Resource and supply management
- **History**: Event logging and state snapshots

### Utilities (`src/utils/`)
- **Units**: Unit conversion and measurement types
- **Geometry**: Spatial calculations and coordinates
- **Validation**: Data validation functions
- **Formatting**: Display formatting utilities

## Examples

The `examples/` directory contains several demonstration programs:

- **basic_simulation.rs**: Basic warship creation and operation
- **sensor_demo.rs**: Sensor system demonstration
- **navigation_example.rs**: Navigation and positioning
- **fleet_operations.rs**: Multi-ship fleet operations

Run an example:

```bash
cargo run --example basic_simulation
```

## Documentation

Full API documentation is available at [docs.rs/fmus-warships](https://docs.rs/fmus-warships).

Build documentation locally:

```bash
cargo doc --open
```

## Testing

Run the test suite:

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_destroyer_creation

# Run integration tests
cargo test --test integration_tests
```

## Benchmarks

Performance benchmarks are available:

```bash
cargo bench
```

## Contributing

We welcome contributions! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

### Development Setup

1. Clone the repository:
   ```bash
   git clone https://github.com/mexyusef/fmus-warships.git
   cd fmus-warships
   ```

2. Install Rust (if not already installed):
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

3. Build the project:
   ```bash
   cargo build
   ```

4. Run tests:
   ```bash
   cargo test
   ```

### Code Quality

Ensure code quality before submitting:

```bash
# Format code
cargo fmt

# Check for issues
cargo clippy

# Run all checks
cargo fmt && cargo clippy && cargo test
```

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Support

- **Documentation**: [docs.rs/fmus-warships](https://docs.rs/fmus-warships)
- **Issues**: [GitHub Issues](https://github.com/mexyusef/fmus-warships/issues)
- **Discussions**: [GitHub Discussions](https://github.com/mexyusef/fmus-warships/discussions)
