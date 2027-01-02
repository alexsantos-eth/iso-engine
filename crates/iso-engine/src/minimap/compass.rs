use iso_engine_core::minimap::Bearing;
use macroquad::prelude::*;

/// A plain look for a compass, for a game without art of its own for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CompassStyle {
    /// Its face.
    pub face: Color,
    /// The edge of the face.
    pub ring: Color,
    /// Width of that edge, as a share of the whole.
    pub ring_share: f32,
    /// The half of the needle that points.
    pub needle: Color,
    /// The other half.
    pub tail: Color,
    /// Length of the needle, as a share of the whole.
    pub length_share: f32,
    /// Width of the needle, as a share of the whole.
    pub width_share: f32,
}

impl CompassStyle {
    /// A pale face with a red and grey needle.
    pub const DEFAULT: Self = Self {
        face: Color::from_rgba(244, 236, 216, 255),
        ring: Color::from_rgba(28, 30, 42, 255),
        ring_share: 0.08,
        needle: Color::from_rgba(214, 66, 54, 255),
        tail: Color::from_rgba(120, 124, 138, 255),
        length_share: 0.7,
        width_share: 0.18,
    };

    /// Draws it `width` pixels wide. Without a `way` to point at, it has no needle.
    pub fn draw(&self, middle: (f32, f32), width: f32, way: Option<Bearing>) {
        let radius = width / 2.0;
        draw_poly(middle.0, middle.1, 48, radius, 0.0, self.ring);
        let face = radius - width * self.ring_share;
        draw_poly(middle.0, middle.1, 48, face, 0.0, self.face);
        let Some(way) = way else { return };
        let (right, down) = way.direction();
        let ahead = vec2(right as f32, down as f32);
        let middle = Vec2::from(middle);
        let tip = ahead * width * self.length_share / 2.0;
        let side = ahead.perp() * width * self.width_share / 2.0;
        draw_triangle(middle + tip, middle - side, middle + side, self.needle);
        draw_triangle(middle - tip, middle - side, middle + side, self.tail);
    }
}

impl Default for CompassStyle {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "compass.test.rs"]
mod tests;
