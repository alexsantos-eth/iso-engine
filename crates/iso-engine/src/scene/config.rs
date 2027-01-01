use crate::lights::LightMapConfig;
use crate::sprites::SpriteConfig;

/// How light shapes what is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadingConfig {
    /// Light of a face in shade, as a share of its colour.
    pub ambient: f32,
    /// The lowest sun, as its height from 0 to 1, that still lights the ground fully; lower ones leave it dimmer.
    pub sun_floor: f32,
    /// Where the moon is: right, left and up in the axes of the normal maps.
    pub moon_direction: [f32; 3],
    /// The colour of its light.
    pub moon_colour: [f32; 3],
    /// How strong the rim of moonlight is on what stands.
    pub moon_rim: f32,
    /// How strong it is on the ground.
    pub moon_rim_ground: f32,
    /// How much a lamp brightens what faces it and darkens what does not.
    pub fire_shaping: f32,
    /// The colour a fire gives to what faces it.
    pub fire_colour: [f32; 3],
    /// The colour a cold lamp gives.
    pub cold_colour: [f32; 3],
    /// How soon a face takes the colour of a lamp as its light grows.
    pub fire_tint: f32,
    /// How much of that colour a sprite takes at most.
    pub fire_heat: f32,
    /// How much a sheet of poses takes.
    pub fire_heat_sheet: f32,
}

impl ShadingConfig {
    /// Soft shade, a faint moon and warm fires.
    pub const DEFAULT: Self = Self {
        ambient: 0.375,
        sun_floor: 0.6,
        moon_direction: [-0.45, -0.25, 0.86],
        moon_colour: [1.1, 1.05, 1.25],
        moon_rim: 0.18,
        moon_rim_ground: 0.05,
        fire_shaping: 2.0,
        fire_colour: [1.0, 0.45, 0.04],
        cold_colour: [0.3, 0.62, 1.0],
        fire_tint: 10.0,
        fire_heat: 0.32,
        fire_heat_sheet: 0.05,
    };
}

impl Default for ShadingConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The look of the water.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterLook {
    /// The colour at the shore.
    pub shallow: [f32; 3],
    /// The colour on the way to deep water.
    pub middle: [f32; 3],
    /// The colour far from the shore.
    pub deep: [f32; 3],
    /// Cells from the shore to the deepest colour.
    pub deep_reach: f32,
    /// The light the net of waves adds.
    pub lines: [f32; 3],
    /// The colour of foam.
    pub foam: [f32; 3],
    /// The colour of its thin parts against a bank.
    pub foam_shade: [f32; 3],
    /// Cells the foam reaches from the shore, before the swell moves it.
    pub foam_reach: f32,
    /// How steep the swell is for the glints of the sun.
    pub tilt: f32,
    /// How strong those glints are; 0 turns them off.
    pub glint: f32,
    /// The colour of the glints.
    pub glint_colour: [f32; 3],
}

impl WaterLook {
    /// A clear turquoise sea.
    pub const DEFAULT: Self = Self {
        shallow: [0.30, 0.82, 0.82],
        middle: [0.12, 0.62, 0.88],
        deep: [0.06, 0.34, 0.78],
        deep_reach: 5.0,
        lines: [0.55, 0.98, 1.0],
        foam: [0.97, 0.99, 1.0],
        foam_shade: [0.62, 0.84, 0.92],
        foam_reach: 0.5,
        tilt: 3.2,
        glint: 0.5,
        glint_colour: [1.0, 0.95, 0.8],
    };
}

impl Default for WaterLook {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The look of the scene, fixed when its shader is loaded.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneConfig {
    /// How light shapes what is drawn.
    pub light: ShadingConfig,
    /// The look of the water.
    pub water: WaterLook,
    /// The configuration of the light maps it reads.
    pub lights: LightMapConfig,
    /// The `ripple` of the atlas's `SpriteConfig`.
    pub ripple: f32,
}

impl SceneConfig {
    /// The engine's look.
    pub const DEFAULT: Self = Self {
        light: ShadingConfig::DEFAULT,
        water: WaterLook::DEFAULT,
        lights: LightMapConfig::DEFAULT,
        ripple: SpriteConfig::DEFAULT.ripple,
    };
}

impl Default for SceneConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;
