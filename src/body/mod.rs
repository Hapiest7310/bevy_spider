use bevy::prelude::{Mesh, Vec2};

pub struct BodyMeshConfig {
    pub resolution: u32,
}

impl Default for BodyMeshConfig {
    fn default() -> Self {
        Self { resolution: 32 }
    }
}

pub fn create_body_segment_mesh(half_size: Vec2, _config: &BodyMeshConfig) -> Mesh {
    Mesh::from(bevy::math::primitives::Ellipse::new(
        half_size.x,
        half_size.y,
    ))
}

pub fn create_circle_mesh(radius: f32, _resolution: u32) -> Mesh {
    Mesh::from(bevy::math::primitives::Circle::new(radius))
}

pub fn create_ellipse_mesh(half_size: Vec2, _resolution: u32) -> Mesh {
    Mesh::from(bevy::math::primitives::Ellipse::new(
        half_size.x,
        half_size.y,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_circle_mesh_creation() {
        let mesh = create_circle_mesh(50.0, 32);
        assert!(mesh.contains_attribute(Mesh::ATTRIBUTE_POSITION));
    }

    #[test]
    fn test_ellipse_mesh_creation() {
        let half_size = Vec2::new(25.0, 40.0);
        let mesh = create_ellipse_mesh(half_size, 32);
        assert!(mesh.contains_attribute(Mesh::ATTRIBUTE_POSITION));
    }

    #[test]
    fn test_body_segment_mesh_creation() {
        let half_size = Vec2::new(20.0, 30.0);
        let config = BodyMeshConfig::default();
        let mesh = create_body_segment_mesh(half_size, &config);
        assert!(mesh.contains_attribute(Mesh::ATTRIBUTE_POSITION));
    }

    #[test]
    fn test_body_mesh_config_default() {
        let config = BodyMeshConfig::default();
        assert_eq!(config.resolution, 32);
    }

    #[test]
    fn test_custom_resolution() {
        let config = BodyMeshConfig { resolution: 64 };
        assert_eq!(config.resolution, 64);
    }
}
