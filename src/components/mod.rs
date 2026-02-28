use crate::config::{GaitPattern, JointConstraints};
use bevy::prelude::{Component, Entity, Vec2};

#[derive(Component, Debug, Clone)]
pub struct Spider {
    pub config_handle: Entity,
}

#[derive(Component, Debug, Clone)]
pub struct BodySegment {
    pub segment_index: usize,
    pub local_offset: Vec2,
}

#[derive(Component, Debug, Clone)]
pub struct Leg {
    pub leg_index: usize,
    pub side: LegSide,
    pub hip_position: Vec2,
    pub target_position: Vec2,
    pub current_positions: Vec<Vec2>,
    pub joint_angles: Vec<f32>,
    pub phase: f32,
    pub state: LegState,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LegSide {
    Left,
    Right,
}

impl LegSide {
    pub fn sign(&self) -> f32 {
        match self {
            LegSide::Left => 1.0,
            LegSide::Right => -1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LegState {
    Idle,
    Moving,
    Planting,
}

#[derive(Component, Debug, Clone)]
pub struct LegSegment {
    pub leg_index: usize,
    pub segment_index: usize,
    pub length: f32,
    pub width: f32,
}

#[derive(Component, Debug, Clone)]
pub struct SpiderMovement {
    pub velocity: Vec2,
    pub target_velocity: Vec2,
    pub max_speed: f32,
    pub acceleration: f32,
    pub facing_direction: f32,
}

impl Default for SpiderMovement {
    fn default() -> Self {
        Self {
            velocity: Vec2::ZERO,
            target_velocity: Vec2::ZERO,
            max_speed: 150.0,
            acceleration: 500.0,
            facing_direction: 0.0,
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct SpiderAnimationState {
    pub time: f32,
    pub gait_pattern: GaitPattern,
    pub walk_cycle_speed: f32,
    pub leg_phases: Vec<f32>,
}

impl Default for SpiderAnimationState {
    fn default() -> Self {
        Self {
            time: 0.0,
            gait_pattern: GaitPattern::Alternating,
            walk_cycle_speed: 5.0,
            leg_phases: Vec::new(),
        }
    }
}

#[derive(Component, Debug, Clone)]
pub struct JointConstraint {
    pub constraints: Vec<JointConstraints>,
}

#[derive(Component, Debug, Clone)]
pub struct SpiderConfigResource {
    pub body_scale: f32,
    pub leg_scale: f32,
}

impl Default for SpiderConfigResource {
    fn default() -> Self {
        Self {
            body_scale: 1.0,
            leg_scale: 1.0,
        }
    }
}
