use bevy::prelude::Vec2;

#[derive(Debug, Clone)]
pub struct SpiderConfig {
    pub body: BodyConfig,
    pub legs: LegConfig,
    pub animation: AnimationConfig,
    pub colors: SpiderColors,
}

impl Default for SpiderConfig {
    fn default() -> Self {
        Self {
            body: BodyConfig::default(),
            legs: LegConfig::default(),
            animation: AnimationConfig::default(),
            colors: SpiderColors::default(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BodyConfig {
    pub segments: Vec<BodySegment>,
}

impl Default for BodyConfig {
    fn default() -> Self {
        Self {
            segments: vec![
                BodySegment {
                    segment_type: BodySegmentType::Abdomen,
                    size: Vec2::new(40.0, 50.0),
                    local_offset: Vec2::new(-30.0, 0.0),
                },
                BodySegment {
                    segment_type: BodySegmentType::Thorax,
                    size: Vec2::new(30.0, 25.0),
                    local_offset: Vec2::new(0.0, 0.0),
                },
                BodySegment {
                    segment_type: BodySegmentType::Head,
                    size: Vec2::new(25.0, 20.0),
                    local_offset: Vec2::new(25.0, 0.0),
                },
            ],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BodySegmentType {
    Abdomen,
    Thorax,
    Head,
}

#[derive(Debug, Clone)]
pub struct BodySegment {
    pub segment_type: BodySegmentType,
    pub size: Vec2,
    pub local_offset: Vec2,
}

#[derive(Debug, Clone)]
pub struct LegConfig {
    pub num_legs: usize,
    pub joints_per_leg: usize,
    pub segment_lengths: Vec<f32>,
    pub segment_widths: Vec<f32>,
    pub joint_constraints: Vec<JointConstraints>,
    pub hip_offsets: Vec<Vec2>,
    pub default_angles: Vec<f32>,
    pub reach_distance: f32,
}

impl Default for LegConfig {
    fn default() -> Self {
        let num_legs = 8;
        let joints_per_leg = 3;

        let segment_lengths = vec![20.0, 18.0, 12.0];
        let segment_widths = vec![6.0, 5.0, 3.0];

        let mut joint_constraints = Vec::new();
        for _i in 0..joints_per_leg {
            joint_constraints.push(JointConstraints {
                min_angle: -std::f32::consts::PI * 0.6,
                max_angle: std::f32::consts::PI * 0.6,
            });
        }

        let mut hip_offsets = Vec::new();
        let mut default_angles = Vec::new();

        for i in 0..num_legs {
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let row = i / 2;
            let row_factor = row as f32;

            let base_angle =
                -std::f32::consts::PI * 0.3 + (row_factor * std::f32::consts::PI * 0.15);
            let angle = base_angle * side;

            hip_offsets.push(Vec2::new(-10.0 + row_factor * 12.0, side * 10.0));
            default_angles.push(angle);
        }

        Self {
            num_legs,
            joints_per_leg,
            segment_lengths,
            segment_widths,
            joint_constraints,
            hip_offsets,
            default_angles,
            reach_distance: 60.0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct JointConstraints {
    pub min_angle: f32,
    pub max_angle: f32,
}

impl JointConstraints {
    pub fn clamp(&self, angle: f32) -> f32 {
        angle.clamp(self.min_angle, self.max_angle)
    }
}

#[derive(Debug, Clone)]
pub struct AnimationConfig {
    pub gait_pattern: GaitPattern,
    pub walk_speed: f32,
    pub step_height: f32,
    pub body_sway_amount: f32,
    pub body_sway_frequency: f32,
}

impl Default for AnimationConfig {
    fn default() -> Self {
        Self {
            gait_pattern: GaitPattern::Alternating,
            walk_speed: 2.0,
            step_height: 10.0,
            body_sway_amount: 0.05,
            body_sway_frequency: 4.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GaitPattern {
    Alternating,
    Ripple,
    Simultaneous,
}

impl GaitPattern {
    pub fn get_leg_phases(&self, num_legs: usize) -> Vec<f32> {
        match self {
            GaitPattern::Alternating => {
                let mut phases = Vec::with_capacity(num_legs);
                for i in 0..num_legs {
                    let phase = if i % 2 == 0 {
                        0.0
                    } else {
                        std::f32::consts::PI
                    };
                    phases.push(phase);
                }
                phases
            }
            GaitPattern::Ripple => {
                let mut phases = Vec::with_capacity(num_legs);
                let phase_step = std::f32::consts::PI * 2.0 / num_legs as f32;
                for i in 0..num_legs {
                    phases.push(i as f32 * phase_step);
                }
                phases
            }
            GaitPattern::Simultaneous => {
                vec![0.0; num_legs]
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct SpiderColors {
    pub abdomen: bevy::prelude::Color,
    pub thorax: bevy::prelude::Color,
    pub head: bevy::prelude::Color,
    pub legs: bevy::prelude::Color,
}

impl Default for SpiderColors {
    fn default() -> Self {
        Self {
            abdomen: bevy::prelude::Color::srgb(0.15, 0.1, 0.2),
            thorax: bevy::prelude::Color::srgb(0.2, 0.15, 0.25),
            head: bevy::prelude::Color::srgb(0.25, 0.2, 0.3),
            legs: bevy::prelude::Color::srgb(0.18, 0.12, 0.22),
        }
    }
}

impl SpiderColors {
    pub fn for_segment(&self, segment_type: BodySegmentType) -> bevy::prelude::Color {
        match segment_type {
            BodySegmentType::Abdomen => self.abdomen,
            BodySegmentType::Thorax => self.thorax,
            BodySegmentType::Head => self.head,
        }
    }
}

#[cfg(test)]
mod tests;
