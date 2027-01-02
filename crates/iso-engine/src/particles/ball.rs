use iso_engine_core::projection::ProjectionConfig;
use iso_engine_core::scene_order::DrawKey;
use macroquad::prelude::Color;

use super::{AirPoint, GlowShapes, push_glow};
use crate::sprites::SpriteDraw;

/// How a round ball of light looks, such as one of the many that make a flame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BallStyle {
    /// The width and the height of its bright crown, as shares of the ball's.
    pub crown: (f64, f64),
    /// How far over the middle the crown is, as a share of half the height.
    pub crown_lift: f64,
    /// How its shapes are cut.
    pub shapes: GlowShapes,
}

impl BallStyle {
    /// A ball lit from above.
    pub const DEFAULT: Self = Self {
        crown: (0.68, 0.6),
        crown_lift: 0.28,
        shapes: GlowShapes::DEFAULT,
    };

    /// Queues a ball `size` tiles wide that rests on `at`, with the tones of its crown and its body.
    pub fn push(
        &self,
        key: DrawKey,
        (at, size): (AirPoint, f64),
        (crown, body): (Color, Color),
        projection: ProjectionConfig,
        out: &mut Vec<SpriteDraw>,
    ) {
        let block = projection
            .elevation_step
            .unwrap_or(projection.tile_height / 2.0);
        let foot = at.on_screen(projection);
        let wide = size * projection.tile_width / 2.0;
        let tall = (size * block + size * projection.tile_height) / 2.0;
        let middle = (foot.0, foot.1 - size * block / 2.0);
        push_glow(key, self.shapes.dot(middle, (wide, tall)), body, out);
        let top = (middle.0, middle.1 - tall * self.crown_lift);
        let radii = (wide * self.crown.0, tall * self.crown.1);
        push_glow(key, self.shapes.dot(top, radii), crown, out);
    }
}

impl Default for BallStyle {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "ball.test.rs"]
mod tests;
