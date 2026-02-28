pub mod body;
pub mod components;
pub mod config;
pub mod legs;
pub mod spawn;

pub use components::Spider;
pub use config::*;

use bevy::prelude::{App, AssetApp, Mesh, Plugin, Update};
use bevy::sprite_render::ColorMaterial;

pub struct ProceduralSpiderPlugin;

impl Plugin for ProceduralSpiderPlugin {
    fn build(&self, app: &mut App) {
        app.init_asset::<spawn::SpiderConfigAsset>()
            .add_systems(Update, spawn_example_spider);
    }
}

fn spawn_example_spider(
    _commands: bevy::prelude::Commands,
    _meshes: bevy::prelude::ResMut<bevy::prelude::Assets<Mesh>>,
    _materials: bevy::prelude::ResMut<bevy::prelude::Assets<ColorMaterial>>,
) {
}

pub fn spawn_spider_with_config(
    commands: &mut bevy::prelude::Commands,
    config: &SpiderConfig,
    meshes: &mut bevy::prelude::Assets<Mesh>,
    materials: &mut bevy::prelude::Assets<ColorMaterial>,
    position: bevy::prelude::Vec2,
) -> bevy::prelude::Entity {
    spawn::spawn_spider(commands, config, meshes, materials, position)
}

pub mod prelude {
    pub use crate::body::{
        create_body_segment_mesh, create_circle_mesh, create_ellipse_mesh, BodyMeshConfig,
    };
    pub use crate::components::{Spider, SpiderMovement};
    pub use crate::config::*;
    pub use crate::legs::{create_leg_segment_mesh, create_tapered_leg_segments, LegMeshConfig};
    pub use crate::spawn::{spawn_spider, spawn_spider_at, SpiderConfigAsset, SpiderConfigHandle};
    pub use crate::spawn_spider_with_config;
    pub use crate::ProceduralSpiderPlugin;
}
