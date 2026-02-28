use bevy::math::primitives::Capsule2d;
use bevy::prelude::Mesh;

pub struct LegMeshConfig {
    pub resolution: u32,
}

impl Default for LegMeshConfig {
    fn default() -> Self {
        Self { resolution: 16 }
    }
}

pub fn create_leg_segment_mesh(length: f32, width: f32, _config: &LegMeshConfig) -> Mesh {
    let half_length = length / 2.0;
    let half_width = width / 2.0;

    Mesh::from(Capsule2d::new(half_width, half_length))
}

pub fn create_tapered_leg_segments(
    segment_lengths: &[f32],
    segment_widths: &[f32],
    config: &LegMeshConfig,
) -> Vec<Mesh> {
    assert_eq!(
        segment_lengths.len(),
        segment_widths.len(),
        "Length and width arrays must have same length"
    );

    segment_lengths
        .iter()
        .zip(segment_widths.iter())
        .map(|(&length, &width)| create_leg_segment_mesh(length, width, config))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_leg_segment_mesh_creation() {
        let config = LegMeshConfig::default();
        let mesh = create_leg_segment_mesh(20.0, 6.0, &config);
        assert!(mesh.contains_attribute(Mesh::ATTRIBUTE_POSITION));
    }

    #[test]
    fn test_tapered_leg_segments() {
        let lengths = vec![20.0, 15.0, 10.0];
        let widths = vec![6.0, 4.0, 2.0];
        let config = LegMeshConfig::default();

        let meshes = create_tapered_leg_segments(&lengths, &widths, &config);

        assert_eq!(meshes.len(), 3);
    }

    #[test]
    #[should_panic]
    fn test_mismatched_lengths_and_widths() {
        let lengths = vec![20.0, 15.0];
        let widths = vec![6.0];
        let config = LegMeshConfig::default();

        create_tapered_leg_segments(&lengths, &widths, &config);
    }

    #[test]
    fn test_leg_mesh_config_default() {
        let config = LegMeshConfig::default();
        assert_eq!(config.resolution, 16);
    }
}
