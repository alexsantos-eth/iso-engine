use super::ClumpConfig;

/// How an atlas draws its sprites.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpriteConfig {
    /// The asset that is nothing but opaque white: shadows, light and particles are cut from it.
    pub white_patch: &'static str,
    /// Texels each frame is pulled in by on every side, so that its neighbours never show.
    pub inset: f32,
    /// How far the waves shake a reflection sideways at most, in texels of what it mirrors.
    pub ripple: f32,
    /// The layer of what stands on the ground, which is what can hide a light.
    pub standing_layer: i32,
    /// Corners round the rim of a soft shadow.
    pub ellipse_segments: usize,
    /// The shape of the particles.
    pub clumps: ClumpConfig,
}

impl SpriteConfig {
    /// The engine's values.
    pub const DEFAULT: Self = Self {
        white_patch: "/assets/shadow/white.png",
        inset: 0.5,
        ripple: 3.5,
        standing_layer: 3,
        ellipse_segments: 20,
        clumps: ClumpConfig::DEFAULT,
    };
}

impl Default for SpriteConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;
