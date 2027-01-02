use iso_engine_core::projection::ProjectionConfig;
use iso_engine_core::scene_order::DrawKey;
use macroquad::prelude::Color;

use super::{AirPoint, GlowShapes, push_glow, with_alpha};
use crate::sprites::{GlowQuad, SpriteDraw};

/// How a spark looks: a halo, a streak under it as it climbs and a bright point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SparkStyle {
    /// The radius of the halo, as a multiple of the spark's.
    pub halo: f64,
    /// The tone of the halo; its alpha is how strong it is.
    pub halo_tone: Color,
    /// How long the streak is, as a multiple of the radius, and its share of the light.
    pub streak: (f64, f32),
    /// The radius of the bright point, as a share of the spark's.
    pub point: f64,
    /// Pixels of the smallest spark, however far it is seen from.
    pub least: f64,
    /// How its shapes are cut.
    pub shapes: GlowShapes,
}

impl SparkStyle {
    /// A warm spark off a flame.
    pub const DEFAULT: Self = Self {
        halo: 4.5,
        halo_tone: Color::new(1.0, 154.0 / 255.0, 60.0 / 255.0, 0.32),
        streak: (4.0, 0.85),
        point: 0.8,
        least: 0.8,
        shapes: GlowShapes::DEFAULT,
    };

    /// Queues a spark `size` tiles wide at `at`, with the tones of its point and its streak, lit by `glow`.
    pub fn push(
        &self,
        key: DrawKey,
        (at, size): (AirPoint, f64),
        (point, streak): (Color, Color),
        glow: f32,
        projection: ProjectionConfig,
        out: &mut Vec<SpriteDraw>,
    ) {
        if glow <= 0.0 {
            return;
        }
        let head = at.on_screen(projection);
        let radius = (size * projection.tile_width / 2.0).max(self.least);
        let halo = radius * self.halo;
        let halo = self.shapes.spot(head, (halo, halo), 1.0);
        push_glow(
            key,
            halo,
            with_alpha(self.halo_tone, glow * self.halo_tone.a),
            out,
        );
        let (length, share) = self.streak;
        let (wide, thin, end) = (radius * 0.8, radius * 0.2, head.1 + radius * length);
        let tail = GlowQuad {
            corners: [
                (head.0 - wide, head.1),
                (head.0 + wide, head.1),
                (head.0 + thin, end),
                (head.0 - thin, end),
            ],
            alphas: [1.0, 1.0, 0.0, 0.0],
        };
        push_glow(key, vec![tail], with_alpha(streak, glow * share), out);
        let dot = radius * self.point;
        let dot = self.shapes.dot(head, (dot, dot));
        push_glow(key, dot, with_alpha(point, glow), out);
    }
}

impl Default for SparkStyle {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "spark.test.rs"]
mod tests;
