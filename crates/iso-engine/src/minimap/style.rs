use macroquad::prelude::*;

use super::Minimap;

/// A plain look for the map, for a game without art of its own for it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MinimapStyle {
    /// Share of the width that the land takes. The rest is the ring.
    pub land_share: f32,
    /// The ring around it.
    pub ring: Color,
    /// Width of a sign, as a share of the whole.
    pub mark_share: f32,
    /// Width of the player in the middle, as a share of the whole.
    pub pin_share: f32,
    /// Colour of the player.
    pub pin: Color,
    /// Edge of the signs and of the player.
    pub outline: Color,
}

impl MinimapStyle {
    /// A dark ring, and a white dot for the player.
    pub const DEFAULT: Self = Self {
        land_share: 0.92,
        ring: Color::from_rgba(28, 30, 42, 255),
        mark_share: 0.05,
        pin_share: 0.07,
        pin: WHITE,
        outline: Color::from_rgba(28, 30, 42, 255),
    };

    /// Draws the map `width` pixels wide, with a dot of the colour that `colour` gives each sign.
    pub fn draw<K>(
        &self,
        map: &Minimap<K>,
        middle: (f32, f32),
        width: f32,
        colour: impl Fn(&K) -> Color,
    ) {
        draw_poly(middle.0, middle.1, 64, width / 2.0, 0.0, self.ring);
        let land = width * self.land_share;
        map.draw_land(middle, land);
        for (kind, at) in map.placed_marks(middle, land) {
            self.dot(at, width * self.mark_share, colour(kind));
        }
        self.dot(middle, width * self.pin_share, self.pin);
    }

    /// A dot with its edge.
    fn dot(&self, (x, y): (f32, f32), width: f32, colour: Color) {
        draw_circle(x, y, width * 0.65, self.outline);
        draw_circle(x, y, width * 0.5, colour);
    }
}

impl Default for MinimapStyle {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "style.test.rs"]
mod tests;
