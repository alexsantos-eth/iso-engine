use macroquad::prelude::*;

use super::depth_map::{DEPTH_MAP, GRADE_DEPTH_GLSL};
use super::lens::{BOKEH_TURN_GLSL, glow_lens_glsl, lens_glsl};
use super::{DepthConfig, DepthFrame, DepthMap, LensConfig, PhaseGrade, glsl_vec3};
use crate::gpu::{ShaderError, load_glsl, opaque_pipeline};
use crate::lights::{GlowTarget, LightMap, LightMapConfig};

/// The texture with the light of windows and doors.
const GLOW_MAP: &str = "GlowMap";

/// The texture with the pools, the halos and the blooms of the lamps.
const FIRE_GLOW: &str = "FireGlow";

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;

#ifdef GL_FRAGMENT_PRECISION_HIGH
varying highp vec2 uv;
#else
varying mediump vec2 uv;
#endif

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    uv = texcoord;
}"#;

const FRAGMENT_HEAD: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif

#ifdef GL_FRAGMENT_PRECISION_HIGH
varying highp vec2 uv;
#else
varying mediump vec2 uv;
#endif

uniform sampler2D Texture;
uniform vec4 Tint;
uniform vec4 Lift;
uniform float Saturation;
uniform float Moon;
uniform vec2 TexelSize;
uniform float MenuBlur;
uniform sampler2D FireGlow;
uniform float FireOn;
uniform sampler2D GlowMap;
uniform float GlowOn;
uniform vec4 Haze;
uniform float HazeFocus;
"#;

const FRAGMENT_BODY: &str = r#"
void main() {
    vec2 seen = effectWarp(uv);
    float radius = max(blurRadius(seen), MenuBlur);
    float focus = max(1.0 - radius / MaxBlurRadius, 0.0);
    vec3 colour = bokeh(seen, radius);
    colour = effectScene(colour, seen);
    colour = lensTone(colour, focus);
    vec4 fires = vec4(0.0);
    if (FireOn > 0.5) {
        fires = texture2D(FireGlow, vec2(uv.x, 1.0 - uv.y)) * vec4(WASH_RANGE, WASH_RANGE, BLOOM_RANGE, 1.0);
    }
    float ember = Moon * smoothstep(0.3, 0.8, colour.r - colour.b) * fires.w;
    float luma = dot(colour, vec3(0.299, 0.587, 0.114));
    colour = mix(vec3(luma), colour, Saturation);
    float tone = dot(colour, vec3(0.299, 0.587, 0.114));
    vec3 moonlit = tone * mix(MOON_SHADE, MOON_LIT, smoothstep(0.08, 0.45, tone));
    colour = mix(colour, moonlit, Moon * MOON_TONE * (1.0 - ember));
    vec3 graded = colour * Tint.rgb * vignette(uv) + Lift.rgb;
    graded = mix(graded, Haze.rgb, hazeShare(uv) * Haze.a);
    float cold = clamp(1.0 - fires.w / clamp(fires.x * EMBER_REACH, 0.004, 1.0), 0.0, 1.0);
    vec3 warm = mix(POOL_COLOUR, BOLT_COLOUR, cold);
    colour = graded + colour * warm * (fires.x * POOL_GAIN + ember * EMBER_GAIN) + warm * fires.y * HALO_GAIN + mix(BLOOM_COLOUR, BOLT_COLOUR, cold) * fires.z * BLOOM_GAIN;
    colour = clamp(colour, 0.0, 1.0);
    if (GlowOn > 0.5) {
        vec4 glow = glowBokeh(seen, radius);
        colour = glow.rgb + colour * (1.0 - glow.a);
    }
    colour = effectTone(colour, uv);
    gl_FragColor = vec4(clamp(colour, 0.0, 1.0), 1.0);
}"#;

/// The air between the camera and the far land.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HazeConfig {
    /// How far behind the subject it starts, as a share of the screen's height.
    pub start: f32,
    /// How much further back it takes to be as thick as the phase says.
    pub ramp: f32,
}

impl HazeConfig {
    /// Clear around the subject, and half a screen to thicken.
    pub const DEFAULT: Self = Self {
        start: 0.1,
        ramp: 0.5,
    };
}

impl Default for HazeConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// How the moon colours the night. Colours are red, green and blue, and may go over 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoonConfig {
    /// The colour the dark parts turn to.
    pub shade: [f32; 3],
    /// The colour the lit parts turn to.
    pub lit: [f32; 3],
    /// How much they turn; 0 turns it off.
    pub strength: f32,
}

impl MoonConfig {
    /// Blue shadows and pale lights.
    pub const DEFAULT: Self = Self {
        shade: [0.42, 0.7, 1.4],
        lit: [0.85, 0.9, 1.3],
        strength: 0.4,
    };
}

impl Default for MoonConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The colour and the strength of the light of the lamps on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireLook {
    /// The colour of a warm lamp on what it lights.
    pub warm: [f32; 3],
    /// The colour of its bloom.
    pub bloom: [f32; 3],
    /// The colour of a cold lamp.
    pub cold: [f32; 3],
    /// Strength of the pool of light on the ground.
    pub pool_gain: f32,
    /// Strength of the halo around the flame.
    pub halo_gain: f32,
    /// Strength of the bloom.
    pub bloom_gain: f32,
    /// How much brighter warm things are at night near a lamp.
    pub ember_gain: f32,
}

impl FireLook {
    /// Orange fires and blue cold lamps.
    pub const DEFAULT: Self = Self {
        warm: [1.0, 0.42, 0.12],
        bloom: [1.0, 0.78, 0.18],
        cold: [0.3, 0.62, 1.0],
        pool_gain: 1.5,
        halo_gain: 0.11,
        bloom_gain: 0.2,
        ember_gain: 0.1,
    };
}

impl Default for FireLook {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Everything the last pass over the scene can be told.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradeConfig {
    /// Share of the saturation of each phase that reaches the screen.
    pub saturation: f32,
    /// What is in focus.
    pub depth: DepthConfig,
    /// The glass.
    pub lens: LensConfig,
    /// The air.
    pub haze: HazeConfig,
    /// The night.
    pub moon: MoonConfig,
    /// The light of the lamps.
    pub fire: FireLook,
    /// How the light map was painted; the same one the `LightMap` has.
    pub lights: LightMapConfig,
}

impl GradeConfig {
    /// The defaults of each part, with colours a touch softer than painted.
    pub const DEFAULT: Self = Self {
        saturation: 0.93,
        depth: DepthConfig::DEFAULT,
        lens: LensConfig::DEFAULT,
        haze: HazeConfig::DEFAULT,
        moon: MoonConfig::DEFAULT,
        fire: FireLook::DEFAULT,
        lights: LightMapConfig::DEFAULT,
    };
}

impl Default for GradeConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// An effect of the game over the whole screen, such as being dizzy, that runs inside the last pass.
#[derive(Clone, Debug)]
pub struct ScreenEffect {
    /// GLSL that defines `effectWarp`, `effectScene` and `effectTone`, as the guide says.
    pub glsl: String,
    /// The uniforms it declares.
    pub uniforms: Vec<UniformDesc>,
}

impl Default for ScreenEffect {
    fn default() -> Self {
        Self {
            glsl: NO_EFFECT_GLSL.to_owned(),
            uniforms: Vec::new(),
        }
    }
}

/// An effect that leaves everything as it is.
const NO_EFFECT_GLSL: &str = r#"
vec2 effectWarp(vec2 point) { return point; }
vec3 effectScene(vec3 colour, vec2 point) { return colour; }
vec3 effectTone(vec3 colour, vec2 point) { return colour; }
"#;

/// The share of the haze of its phase a pixel takes, by how far behind the subject it is.
fn haze_glsl(haze: &HazeConfig) -> String {
    format!(
        r#"
float hazeShare(vec2 point) {{
    float gap = HazeFocus - sceneDepth(point, texture2D(DepthMap, point));
    return smoothstep({:?}, {:?}, gap);
}}
"#,
        haze.start,
        haze.start + haze.ramp
    )
}

/// The values of the moon and of the lamps, as GLSL constants.
fn light_glsl(config: &GradeConfig) -> String {
    let GradeConfig {
        moon, fire, lights, ..
    } = config;
    let colours = [
        ("POOL_COLOUR", fire.warm),
        ("BLOOM_COLOUR", fire.bloom),
        ("BOLT_COLOUR", fire.cold),
        ("MOON_SHADE", moon.shade),
        ("MOON_LIT", moon.lit),
    ];
    let numbers = [
        ("POOL_GAIN", fire.pool_gain),
        ("HALO_GAIN", fire.halo_gain),
        ("BLOOM_GAIN", fire.bloom_gain),
        ("EMBER_GAIN", fire.ember_gain),
        ("EMBER_REACH", lights.ember_reach),
        ("WASH_RANGE", lights.wash_range),
        ("BLOOM_RANGE", lights.bloom_range),
        ("MOON_TONE", moon.strength),
    ];
    let colours = colours.map(|(name, value)| format!("const vec3 {name} = {};", glsl_vec3(value)));
    let numbers = numbers.map(|(name, value)| format!("const float {name} = {value:?};"));
    format!("\n{}\n{}", colours.join("\n"), numbers.join("\n"))
}

/// The whole fragment shader.
fn fragment(config: &GradeConfig, effect: &ScreenEffect) -> String {
    [
        FRAGMENT_HEAD,
        GRADE_DEPTH_GLSL,
        &haze_glsl(&config.haze),
        BOKEH_TURN_GLSL,
        &lens_glsl(&config.lens),
        &glow_lens_glsl(&config.lens),
        &effect.glsl,
        &light_glsl(config),
        FRAGMENT_BODY,
    ]
    .concat()
}

/// What the last pass shows this frame. Leave out what your game does not have.
#[derive(Clone, Copy, Default)]
pub struct FrameLook<'a> {
    /// The colour of the moment.
    pub grade: PhaseGrade,
    /// How much of a night it is, from 0 to 1, as `LampConfig::night_share` says.
    pub night: f32,
    /// How far each pixel is, and what is in focus; without it nothing blurs and there is no haze.
    pub depth: Option<(&'a DepthMap, &'a DepthFrame)>,
    /// The light of windows and doors.
    pub glow: Option<&'a GlowTarget>,
    /// The light of the lamps.
    pub lamps: Option<&'a LightMap>,
    /// Radius of a blur over all of it, in pixels, as `BlurFade` gives.
    pub blur: f32,
}

/// The last pass: one draw over the whole screen that gives the scene its final look.
pub struct GradeMaterial {
    material: Material,
    config: GradeConfig,
    sharp: Texture2D,
}

impl GradeMaterial {
    /// Loads the material, with the effect of the game inside.
    pub fn load(config: GradeConfig, effect: &ScreenEffect) -> Result<Self, ShaderError> {
        let own = [
            ("Tint", UniformType::Float4),
            ("Lift", UniformType::Float4),
            ("Saturation", UniformType::Float1),
            ("Moon", UniformType::Float1),
            ("TexelSize", UniformType::Float2),
            ("FocusDepth", UniformType::Float1),
            ("FocalHalfHeight", UniformType::Float1),
            ("TransitionHeight", UniformType::Float1),
            ("MaxBlurRadius", UniformType::Float1),
            ("MenuBlur", UniformType::Float1),
            ("FireOn", UniformType::Float1),
            ("GlowOn", UniformType::Float1),
            ("Haze", UniformType::Float4),
            ("HazeFocus", UniformType::Float1),
        ];
        let params = MaterialParams {
            pipeline_params: opaque_pipeline(),
            uniforms: own
                .into_iter()
                .map(|(name, kind)| UniformDesc::new(name, kind))
                .chain(effect.uniforms.iter().cloned())
                .collect(),
            textures: [DEPTH_MAP, GLOW_MAP, FIRE_GLOW].map(str::to_owned).into(),
        };
        let fragment = fragment(&config, effect);
        Ok(Self {
            material: load_glsl("grade", (VERTEX, &fragment), params)?,
            config,
            sharp: Texture2D::from_rgba8(1, 1, &[255; 4]),
        })
    }

    /// Sets a uniform of the game's effect, for the frames that follow.
    pub fn set_effect<T>(&self, name: &str, value: T) {
        self.material.set_uniform(name, value);
    }

    /// Draws what follows with the material; `texel` is the size of one pixel of the scene.
    pub(super) fn bind(&self, look: &FrameLook<'_>, texel: Vec2) {
        let GradeConfig {
            saturation, depth, ..
        } = self.config;
        let PhaseGrade {
            tint, lift, haze, ..
        } = look.grade;
        let on = |on: bool| if on { 1.0f32 } else { 0.0 };
        let (far, focus, haze_focus) = match look.depth {
            Some((map, frame)) => (map.texture(), frame.focus(), frame.haze_focus()),
            None => (&self.sharp, 0.0, 0.0),
        };
        let material = &self.material;
        material.set_uniform("Tint", vec4(tint.r, tint.g, tint.b, 1.0));
        material.set_uniform("Lift", vec4(lift.r, lift.g, lift.b, 0.0));
        material.set_uniform("Saturation", look.grade.saturation * saturation);
        material.set_uniform("Moon", look.night);
        material.set_uniform("Haze", vec4(haze.r, haze.g, haze.b, haze.a));
        material.set_uniform("HazeFocus", haze_focus);
        material.set_uniform("TexelSize", texel);
        material.set_uniform("MenuBlur", look.blur);
        material.set_uniform("FocusDepth", focus);
        material.set_uniform("FocalHalfHeight", depth.focal_half_height);
        material.set_uniform("TransitionHeight", depth.transition);
        material.set_uniform("MaxBlurRadius", depth.blur_radius(1.0 / texel.y.max(1e-6)));
        material.set_texture(DEPTH_MAP, far.weak_clone());
        material.set_uniform("FireOn", on(look.lamps.is_some()));
        material.set_uniform("GlowOn", on(look.glow.is_some()));
        if let Some(lamps) = look.lamps {
            material.set_texture(FIRE_GLOW, lamps.glow().weak_clone());
        }
        if let Some(glow) = look.glow {
            material.set_texture(GLOW_MAP, glow.texture().weak_clone());
        }
        gl_use_material(material);
    }
}

#[cfg(test)]
#[path = "grade_material.test.rs"]
mod tests;
