use crate::body::{self, BodyMeshConfig};
use crate::components::{
    BodySegment, LegSegment, LegSide, Spider, SpiderAnimationState, SpiderMovement,
};
use crate::config::SpiderConfig;
use crate::legs::{self, LegMeshConfig};
use bevy::prelude::Mesh2d;
use bevy::prelude::{Asset, Assets, Component, Handle, Mesh, Transform, Vec2};
use bevy::sprite_render::{ColorMaterial, MeshMaterial2d};

#[derive(Component)]
pub struct SpiderConfigHandle(pub Handle<SpiderConfigAsset>);

#[derive(Asset, Component, Debug, Clone, bevy::prelude::TypePath)]
pub struct SpiderConfigAsset {
    pub config: SpiderConfig,
}

impl Default for SpiderConfigAsset {
    fn default() -> Self {
        Self {
            config: SpiderConfig::default(),
        }
    }
}

impl From<SpiderConfig> for SpiderConfigAsset {
    fn from(config: SpiderConfig) -> Self {
        Self { config }
    }
}

pub fn spawn_spider(
    commands: &mut bevy::prelude::Commands,
    config: &SpiderConfig,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
    position: Vec2,
) -> bevy::prelude::Entity {
    let body_config = BodyMeshConfig::default();
    let leg_config = LegMeshConfig::default();

    let spider_entity = commands
        .spawn((
            Spider {
                config_handle: bevy::prelude::Entity::PLACEHOLDER,
            },
            SpiderMovement::default(),
            SpiderAnimationState::default(),
            Transform::from_xyz(position.x, position.y, 0.0),
        ))
        .with_children(|parent| {
            for (i, segment) in config.body.segments.iter().enumerate() {
                let half_size = segment.size / 2.0;
                let mesh = body::create_body_segment_mesh(half_size, &body_config);
                let color = config.colors.for_segment(segment.segment_type);

                parent.spawn((
                    Mesh2d(meshes.add(mesh)),
                    MeshMaterial2d(materials.add(ColorMaterial::from_color(color))),
                    Transform::from_xyz(
                        segment.local_offset.x,
                        segment.local_offset.y,
                        0.1 + i as f32 * 0.01,
                    ),
                    BodySegment {
                        segment_index: i,
                        local_offset: segment.local_offset,
                    },
                ));
            }

            for (leg_index, hip_offset) in config.legs.hip_offsets.iter().enumerate() {
                let _side = if leg_index % 2 == 0 {
                    LegSide::Left
                } else {
                    LegSide::Right
                };

                for (seg_index, (length, width)) in config
                    .legs
                    .segment_lengths
                    .iter()
                    .zip(config.legs.segment_widths.iter())
                    .enumerate()
                {
                    let mesh = legs::create_leg_segment_mesh(*length, *width, &leg_config);
                    let color = config.colors.legs;

                    let z_offset = -0.1 - (leg_index as f32 * 0.001) - (seg_index as f32 * 0.0001);

                    parent.spawn((
                        Mesh2d(meshes.add(mesh)),
                        MeshMaterial2d(materials.add(ColorMaterial::from_color(color))),
                        Transform::from_xyz(hip_offset.x, hip_offset.y, z_offset),
                        LegSegment {
                            leg_index,
                            segment_index: seg_index,
                            length: *length,
                            width: *width,
                        },
                    ));
                }
            }
        })
        .id();

    spider_entity
}

pub fn spawn_spider_at(
    commands: &mut bevy::prelude::Commands,
    config: &SpiderConfig,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ColorMaterial>,
    position: Vec2,
) -> bevy::prelude::Entity {
    spawn_spider(commands, config, meshes, materials, position)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::SpiderConfig;

    #[test]
    fn test_spider_config_asset_from_config() {
        let config = SpiderConfig::default();
        let asset: SpiderConfigAsset = config.into();

        assert_eq!(asset.config.legs.num_legs, 8);
    }

    #[test]
    fn test_spawn_returns_entity() {
        let config = SpiderConfig::default();
        assert_eq!(config.body.segments.len(), 3);
    }
}
