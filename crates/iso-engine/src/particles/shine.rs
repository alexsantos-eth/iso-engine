use iso_engine_core::scene_order::DrawKey;
use macroquad::prelude::Color;

use super::{GlowShapes, push_glow, with_alpha};
use crate::sprites::SpriteDraw;

/// How something that shines on its own looks, such as the glass of a lamp.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShineStyle {
    /// The radius of the halo, as a multiple of what shines.
    pub halo: f64,
    /// The tone of the halo; its alpha is how strong it is.
    pub halo_tone: Color,
    /// How tall what shines is against its width.
    pub tall: f64,
    /// How its shapes are cut.
    pub shapes: GlowShapes,
}

impl ShineStyle {
    /// A warm light.
    pub const DEFAULT: Self = Self {
        halo: 3.5,
        halo_tone: Color::new(1.0, 0.62, 0.25, 0.4),
        tall: 1.1,
        shapes: GlowShapes::DEFAULT,
    };

    /// Queues the halo of something `radius` pixels wide at `centre` on the screen, `strength` from 0 to 1.
    pub fn push_halo(
        &self,
        key: DrawKey,
        (centre, radius): ((f64, f64), f64),
        strength: f32,
        out: &mut Vec<SpriteDraw>,
    ) {
        let reach = radius * self.halo;
        let halo = self.shapes.spot(centre, (reach, reach), 1.0);
        let tone = with_alpha(self.halo_tone, self.halo_tone.a * strength);
        push_glow(key, halo, tone, out);
    }

    /// Queues the halo and over it what shines, in `tone`. The alpha of `tone` is the strength of both.
    pub fn push(
        &self,
        key: DrawKey,
        (centre, radius): ((f64, f64), f64),
        tone: Color,
        out: &mut Vec<SpriteDraw>,
    ) {
        self.push_halo(key, (centre, radius), tone.a, out);
        let body = self.shapes.spot(centre, (radius, radius * self.tall), 1.0);
        push_glow(key, body, tone, out);
    }
}

impl Default for ShineStyle {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "shine.test.rs"]
mod tests;
