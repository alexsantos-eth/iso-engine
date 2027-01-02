use iso_engine_core::projection::GridPoint;

use crate::lights::{LampConfig, LampSpot};

/// The light that something in the world gives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shine {
    /// How much light it gives; 1 is a fire on the ground.
    pub light: f32,
    /// Blocks over its feet that the light is at.
    pub height: f64,
    /// It shines without flickering.
    pub steady: bool,
    /// It shines cold, like lightning, and not like fire.
    pub cold: bool,
}

impl Shine {
    /// A fire on the ground.
    pub const FIRE: Self = Self {
        light: 1.0,
        height: LampConfig::DEFAULT.height,
        steady: false,
        cold: false,
    };

    /// The same light from `height` blocks over the feet of what gives it.
    pub const fn at_height(self, height: f64) -> Self {
        Self { height, ..self }
    }

    /// The same light, `light` times as strong as a fire on the ground.
    pub const fn with_light(self, light: f32) -> Self {
        Self { light, ..self }
    }

    /// The lamp of something at `at`, counted from a corner, whose feet are at the level `feet`.
    pub(super) fn spot(&self, at: GridPoint, feet: f64, lamps: &LampConfig) -> LampSpot {
        LampSpot {
            x: at.x,
            y: at.y,
            ground: feet + self.height - lamps.height,
            light: self.light,
            steady: self.steady,
            cold: self.cold,
        }
    }
}

#[cfg(test)]
#[path = "shine.test.rs"]
mod tests;
