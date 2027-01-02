use iso_engine_core::lighting::{PhaseLight, ShadowProjection};
use macroquad::prelude::Color;

use crate::presentation::PhaseGrade;

/// The light of a moment of the day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sky {
    /// The colours of the picture, and the sun that shapes the artwork.
    pub grade: PhaseGrade,
    /// The sun that throws the shadows.
    pub shadows: PhaseLight,
    /// How much of a night it is, from 0 to 1.
    pub night: f32,
}

impl Sky {
    /// A clear midday.
    pub const DEFAULT: Self = Self {
        grade: PhaseGrade {
            shade: Color::new(0.1, 0.14, 0.34, 0.3),
            ..PhaseGrade::NEUTRAL
        },
        shadows: PhaseLight {
            shadow: ShadowProjection {
                dir_x: -0.968,
                dir_y: -0.25,
                stretch: 0.8,
                alpha: 0.42,
            },
            shadow_strength: 1.0,
        },
        night: 0.0,
    };
}

impl Default for Sky {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "sky.test.rs"]
mod tests;
