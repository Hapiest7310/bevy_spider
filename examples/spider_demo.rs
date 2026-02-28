use bevy::prelude::*;
use procedural_spider::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
        .add_plugins(ProceduralSpiderPlugin)
        .add_systems(Startup, setup)
        .add_systems(Update, keyboard_input)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn((Camera2d, Transform::from_xyz(0.0, 0.0, 100.0)));

    let config = SpiderConfig::default();
    spawn_spider_with_config(
        &mut commands,
        &config,
        &mut meshes,
        &mut materials,
        Vec2::ZERO,
    );

    info!("Spider spawned! Use arrow keys to move.");
}

fn keyboard_input(
    keys: Res<ButtonInput<KeyCode>>,
    mut spiders: Query<(&SpiderMovement, &mut Transform)>,
    time: Res<Time>,
) {
    let speed = 200.0;

    for (_movement, mut transform) in &mut spiders {
        let mut direction = Vec2::ZERO;

        if keys.pressed(KeyCode::ArrowLeft) {
            direction.x -= 1.0;
        }
        if keys.pressed(KeyCode::ArrowRight) {
            direction.x += 1.0;
        }
        if keys.pressed(KeyCode::ArrowUp) {
            direction.y += 1.0;
        }
        if keys.pressed(KeyCode::ArrowDown) {
            direction.y -= 1.0;
        }

        if direction.length() > 0.0 {
            direction = direction.normalize();
            transform.translation.x += direction.x * speed * time.delta_secs();
            transform.translation.y += direction.y * speed * time.delta_secs();
        }
    }
}
