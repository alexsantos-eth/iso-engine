use iso_engine_core::touch::StickView;
use macroquad::prelude::{Color, draw_circle, draw_circle_lines};

/// A plain look for the stick, for a game without art of its own for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StickStyle {
    /// Inside of its base.
    pub base: Color,
    /// Edge of its base.
    pub ring: Color,
    /// Width of that edge, in pixels.
    pub ring_width: f32,
    /// The knob.
    pub knob: Color,
    /// The knob while it asks to run.
    pub knob_running: Color,
}

impl StickStyle {
    /// See-through white, and an orange knob to run.
    pub const DEFAULT: Self = Self {
        base: Color::from_rgba(255, 255, 255, 28),
        ring: Color::from_rgba(255, 255, 255, 110),
        ring_width: 2.0,
        knob: Color::from_rgba(255, 255, 255, 170),
        knob_running: Color::from_rgba(255, 150, 60, 220),
    };

    /// Draws the stick while a finger is on it.
    pub fn draw(&self, stick: &StickView) {
        if !stick.active {
            return;
        }
        let ((x, y), (knob_x, knob_y)) = (stick.center, stick.knob);
        draw_circle(x, y, stick.radius, self.base);
        draw_circle_lines(x, y, stick.radius, self.ring_width, self.ring);
        let knob = if stick.run {
            self.knob_running
        } else {
            self.knob
        };
        draw_circle(knob_x, knob_y, stick.knob_radius, knob);
    }
}

impl Default for StickStyle {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "stick_style.test.rs"]
mod tests;
