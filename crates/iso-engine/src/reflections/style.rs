use iso_engine_core::assets::SpriteLayout;
use iso_engine_core::projection::ProjectionConfig;
use iso_engine_core::water::ReflectionConfig;
use macroquad::prelude::Color;

/// How the water shows what stands over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReflectionStyle {
    /// How far a reflection is followed and how the water smears it.
    pub smear: ReflectionConfig,
    /// What it multiplies the artwork by. Its alpha is how strong the reflection is.
    pub tint: Color,
    /// The layer of a cell it is drawn in.
    pub layer: i32,
    /// How far under a sprite the water still shows it, in blocks.
    pub reach: f64,
}

impl ReflectionStyle {
    /// A strong reflection with a hint of blue, in the layer of the baked shadows.
    pub const DEFAULT: Self = Self {
        smear: ReflectionConfig::DEFAULT,
        tint: Color::new(0x9a as f32 / 255.0, 0xc6 as f32 / 255.0, 1.0, 1.0),
        layer: crate::shadows::BakedShadowConfig::DEFAULT.layer,
        reach: 4.0,
    };

    /// Whether the reflection of a sprite with its feet at `feet_y` could be on a screen of `screen` pixels.
    pub fn may_show(
        &self,
        layout: SpriteLayout,
        feet_y: f64,
        projection: ProjectionConfig,
        screen: (f64, f64),
    ) -> bool {
        let down = self.reach * block_height(projection) + layout.height;
        layout.x + layout.width >= 0.0
            && layout.x <= screen.0
            && feet_y <= screen.1
            && feet_y + down >= 0.0
    }
}

impl Default for ReflectionStyle {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The height of a block on the screen.
pub(super) fn block_height(projection: ProjectionConfig) -> f64 {
    let half = projection.tile_height / 2.0;
    projection.elevation_step.unwrap_or(half)
}

#[cfg(test)]
#[path = "style.test.rs"]
mod tests;
