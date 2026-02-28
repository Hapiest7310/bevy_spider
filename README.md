# Procedural Spider Plugin for Bevy

A configurable procedural animated spider plugin for the Bevy game engine (Bevy 0.18). The spider can traverse 2D environments with configurable body structure, leg count, joint configurations, and animation patterns.

## Features

- **Fully Configurable**: Any number of legs, joints, and body segments
- **Procedural Generation**: No external assets required - everything is generated from code
- **Multiple Gait Patterns**: Alternating, Ripple, and Simultaneous leg movement
- **Inverse Kinematics Ready**: Built-in support for IK solver (Phase 3)
- **Dual Rendering**: 
  - GPU rendering via Bevy
  - Terminal rendering via crossterm (no GPU required)

## Requirements

- Rust 1.70+
- Bevy 0.18

## Installation

```toml
# Cargo.toml
[dependencies]
procedural_spider = "0.1"
```

Or use the local path:
```toml
[dependencies]
procedural_spider = { path = "path/to/procedural_spider" }
```

## Quick Start

### GPU Version (Requires GPU)

```rust
use bevy::prelude::*;
use procedural_spider::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        .add_plugins(ProceduralSpiderPlugin)
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((
        Camera2d,
        Transform::from_xyz(0.0, 0.0, 100.0),
    ));

    let config = SpiderConfig::default();
    spawn_spider_with_config(
        &mut commands,
        &config,
        &mut meshes,
        &mut materials,
        Vec2::ZERO,
    );
}
```

### Terminal Version (No GPU Required)

```bash
cargo run --example spider_terminal --features terminal
```

## Configuration

```rust
let config = SpiderConfig {
    body: BodyConfig {
        segments: vec![
            BodySegment { segment_type: BodySegmentType::Abdomen, size: Vec2::new(40.0, 50.0), local_offset: Vec2::new(-30.0, 0.0) },
            BodySegment { segment_type: BodySegmentType::Thorax, size: Vec2::new(30.0, 25.0), local_offset: Vec2::new(0.0, 0.0) },
            BodySegment { segment_type: BodySegmentType::Head, size: Vec2::new(25.0, 20.0), local_offset: Vec2::new(25.0, 0.0) },
        ],
    },
    legs: LegConfig {
        num_legs: 8,
        joints_per_leg: 3,
        segment_lengths: vec![20.0, 18.0, 12.0],
        segment_widths: vec![6.0, 5.0, 3.0],
        ..default()
    },
    animation: AnimationConfig {
        gait_pattern: GaitPattern::Alternating,
        walk_speed: 2.0,
        ..default()
    },
    ..default()
};
```

## Gait Patterns

| Pattern | Description |
|---------|-------------|
| `Alternating` | Left/right legs move alternately |
| `Ripple` | Wave-like motion from back to front |
| `Simultaneous` | All legs move together |

## Examples

```bash
# Run GPU example (requires GPU)
cargo run --example spider_demo

# Run terminal example (no GPU required)
cargo run --example spider_terminal --features terminal

# Run tests
cargo test
```

## Project Structure

```
procedural_spider/
├── src/
│   ├── lib.rs           # Plugin entry point
│   ├── config/          # Configuration structs
│   ├── components/      # Bevy components
│   ├── body/            # Body mesh generation
│   ├── legs/            # Leg segment meshes
│   └── spawn/           # Spider spawning system
├── examples/
│   ├── spider_demo.rs           # GPU rendering
│   └── spider_terminal.rs      # Terminal rendering
└── PLAN.md             # Implementation plan
```

## Roadmap

- [x] Phase 1: Core Data Structures
- [x] Phase 2: Procedural Geometry Generation
- [ ] Phase 3: Inverse Kinematics System
- [ ] Phase 4: Procedural Animation
- [ ] Phase 5: Movement System

## License

MIT
