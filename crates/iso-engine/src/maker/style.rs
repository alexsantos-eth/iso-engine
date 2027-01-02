use macroquad::prelude::Color;

/// How the cell about to be changed is marked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MakerStyle {
    /// The colour of its edge.
    pub outline: Color,
    /// Pixels of that edge.
    pub outline_width: f32,
}

impl MakerStyle {
    /// The engine's own: a thin golden edge.
    pub const DEFAULT: Self = Self {
        outline: Color::new(1.0, 0.8, 0.0, 1.0),
        outline_width: 2.0,
    };
}

impl Default for MakerStyle {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "style.test.rs"]
mod tests;
