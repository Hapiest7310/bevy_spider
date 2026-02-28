use crate::components::{Leg, LegSide, LegState, Spider, SpiderAnimationState, SpiderMovement};
use crate::config::{
    AnimationConfig, BodyConfig, BodySegment, BodySegmentType, GaitPattern, LegConfig,
    SpiderColors, SpiderConfig,
};
use bevy::prelude::Vec2;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_spider_config() {
        let config = SpiderConfig::default();
        assert_eq!(config.legs.num_legs, 8);
        assert_eq!(config.legs.joints_per_leg, 3);
    }

    #[test]
    fn test_body_segments() {
        let config = SpiderConfig::default();
        assert_eq!(config.body.segments.len(), 3);

        let abdomen = &config.body.segments[0];
        assert_eq!(abdomen.segment_type, BodySegmentType::Abdomen);

        let head = &config.body.segments[2];
        assert_eq!(head.segment_type, BodySegmentType::Head);
    }

    #[test]
    fn test_leg_hip_offsets() {
        let config = SpiderConfig::default();
        assert_eq!(config.legs.hip_offsets.len(), 8);

        for (i, offset) in config.legs.hip_offsets.iter().enumerate() {
            let expected_side = if i % 2 == 0 { 1.0 } else { -1.0 };
            assert!((offset.y - expected_side * 10.0).abs() < 0.01);
        }
    }

    #[test]
    fn test_joint_constraints() {
        let config = SpiderConfig::default();
        assert_eq!(config.legs.joint_constraints.len(), 3);

        for constraints in &config.legs.joint_constraints {
            assert!(constraints.min_angle < constraints.max_angle);
        }
    }

    #[test]
    fn test_gait_pattern_phases_alternating() {
        let phases = GaitPattern::Alternating.get_leg_phases(4);
        assert_eq!(phases.len(), 4);
        assert!((phases[0] - 0.0).abs() < 0.01);
        assert!((phases[1] - std::f32::consts::PI).abs() < 0.01);
        assert!((phases[2] - 0.0).abs() < 0.01);
        assert!((phases[3] - std::f32::consts::PI).abs() < 0.01);
    }

    #[test]
    fn test_gait_pattern_phases_ripple() {
        let phases = GaitPattern::Ripple.get_leg_phases(4);
        assert_eq!(phases.len(), 4);

        let phase_diff = phases[1] - phases[0];
        for i in 1..4 {
            assert!((phases[i] - phases[i - 1] - phase_diff).abs() < 0.01);
        }
    }

    #[test]
    fn test_gait_pattern_phases_simultaneous() {
        let phases = GaitPattern::Simultaneous.get_leg_phases(4);
        assert_eq!(phases.len(), 4);
        for phase in phases {
            assert!((phase - 0.0).abs() < 0.01);
        }
    }

    #[test]
    fn test_joint_constraints_clamp() {
        use crate::config::JointConstraints;

        let constraints = JointConstraints {
            min_angle: -1.0,
            max_angle: 1.0,
        };

        assert!((constraints.clamp(0.5) - 0.5).abs() < 0.01);
        assert!((constraints.clamp(2.0) - 1.0).abs() < 0.01);
        assert!((constraints.clamp(-2.0) - (-1.0)).abs() < 0.01);
    }

    #[test]
    fn test_spider_colors_for_segments() {
        let colors = SpiderColors::default();

        assert_ne!(
            colors.for_segment(BodySegmentType::Abdomen),
            colors.for_segment(BodySegmentType::Head)
        );
        assert_ne!(
            colors.for_segment(BodySegmentType::Thorax),
            colors.for_segment(BodySegmentType::Head)
        );
    }

    #[test]
    fn test_segment_lengths_sum() {
        let config = SpiderConfig::default();
        let sum: f32 = config.legs.segment_lengths.iter().sum();
        assert!(sum > 0.0);
        assert_eq!(
            config.legs.segment_lengths.len(),
            config.legs.joints_per_leg as usize
        );
    }

    #[test]
    fn test_custom_spider_config() {
        let config = SpiderConfig {
            body: BodyConfig {
                segments: vec![BodySegment {
                    segment_type: BodySegmentType::Head,
                    size: Vec2::new(20.0, 20.0),
                    local_offset: Vec2::new(10.0, 0.0),
                }],
            },
            legs: LegConfig {
                num_legs: 6,
                joints_per_leg: 2,
                segment_lengths: vec![15.0, 10.0],
                segment_widths: vec![5.0, 3.0],
                joint_constraints: vec![],
                hip_offsets: Vec::new(),
                default_angles: Vec::new(),
                reach_distance: 40.0,
            },
            animation: AnimationConfig::default(),
            colors: SpiderColors::default(),
        };

        assert_eq!(config.legs.num_legs, 6);
        assert_eq!(config.legs.joints_per_leg, 2);
    }

    #[test]
    fn test_animation_config() {
        let anim = AnimationConfig {
            gait_pattern: GaitPattern::Ripple,
            walk_speed: 3.5,
            step_height: 15.0,
            body_sway_amount: 0.1,
            body_sway_frequency: 6.0,
        };

        assert_eq!(anim.walk_speed, 3.5);
        assert!(anim.step_height > 0.0);
    }

    #[test]
    fn test_spider_movement_default() {
        let movement = SpiderMovement::default();
        assert_eq!(movement.velocity, Vec2::ZERO);
        assert_eq!(movement.max_speed, 150.0);
    }

    #[test]
    fn test_leg_side_sign() {
        assert_eq!(LegSide::Left.sign(), 1.0);
        assert_eq!(LegSide::Right.sign(), -1.0);
    }

    #[test]
    fn test_leg_state_default() {
        let leg = Leg {
            leg_index: 0,
            side: LegSide::Left,
            hip_position: Vec2::new(10.0, 5.0),
            target_position: Vec2::new(30.0, 20.0),
            current_positions: Vec::new(),
            joint_angles: Vec::new(),
            phase: 0.0,
            state: LegState::Idle,
        };

        assert_eq!(leg.state, LegState::Idle);
    }
}
