use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams};
use macroquad::prelude::*;

use crate::gpu::{ShaderError, load_glsl};
use crate::presentation::{DEPTH_MIN, DEPTH_SPAN, DepthFrame, DepthMap, DepthStamp, ScreenMap};

const DEPTH_MAP: &str = "DepthMap";

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;

varying lowp vec4 color;
#ifdef GL_FRAGMENT_PRECISION_HIGH
varying highp vec2 uv;
#else
varying mediump vec2 uv;
#endif
varying vec2 pixel;
varying vec3 span;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
    pixel = position.xy;
    span = normal.xyz;
}"#;

const FRAGMENT: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif

varying lowp vec4 color;
#ifdef GL_FRAGMENT_PRECISION_HIGH
varying highp vec2 uv;
#else
varying mediump vec2 uv;
#endif
varying vec2 pixel;
varying vec3 span;

uniform sampler2D Texture;
uniform sampler2D DepthMap;
uniform vec3 Screen;

void main() {
    vec4 stored = texture2D(DepthMap, vec2(pixel.x / Screen.x, 1.0 - pixel.y / Screen.y));
    if (stored.b > 0.5) {
        float code = floor(stored.r * 255.0 + 0.5) * 256.0 + floor(stored.g * 255.0 + 0.5);
        float scene = code / 65535.0 * 3.0 + -1.0;
        float own = clamp((pixel.y + span.z) / Screen.y, span.x, span.y);
        if (scene > own + Screen.z) {
            discard;
        }
    }
    gl_FragColor = color * texture2D(Texture, uv);
}"#;

fn pipeline() -> PipelineParams {
    PipelineParams {
        color_blend: Some(BlendState::new(
            Equation::Add,
            BlendFactor::Value(BlendValue::SourceAlpha),
            BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
        )),
        alpha_blend: Some(BlendState::new(
            Equation::Add,
            BlendFactor::One,
            BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
        )),
        ..Default::default()
    }
}

/// What the `normal` of a vertex of light carries; `flat` light lies on the ground and reads each pixel's depth.
pub fn depth_span(stamp: DepthStamp, flat: bool) -> Vec3 {
    if flat {
        vec3(DEPTH_MIN, DEPTH_MIN + DEPTH_SPAN, stamp.lift)
    } else {
        vec3(stamp.least, stamp.most, stamp.lift)
    }
}

/// Draws light that what stands in front of it covers, such as that of a window on the ground.
pub struct GlowMaterial {
    material: Material,
}

impl GlowMaterial {
    /// Loads the material.
    pub fn load() -> Result<Self, ShaderError> {
        let params = MaterialParams {
            pipeline_params: pipeline(),
            textures: vec![DEPTH_MAP.to_owned()],
            uniforms: vec![UniformDesc::new("Screen", UniformType::Float3)],
        };
        let material = load_glsl("glow", (VERTEX, FRAGMENT), params)?;
        Ok(Self { material })
    }

    /// Says what covers the light: what `depth` holds of this `frame`. Once per frame is enough.
    pub fn aim(&self, depth: &DepthMap, frame: &DepthFrame) {
        self.material
            .set_texture(DEPTH_MAP, depth.texture().weak_clone());
        self.material.set_uniform(
            "Screen",
            vec3(screen_width(), frame.height(), frame.tolerance()),
        );
    }

    /// Draws what follows with the material.
    pub fn begin(&self) {
        gl_use_material(&self.material);
    }

    /// Goes back to Macroquad's own material.
    pub fn end(&self) {
        gl_use_default_material();
    }
}

/// Where the light of windows and doors is drawn: clear where there is none.
pub struct GlowTarget {
    map: ScreenMap,
}

impl GlowTarget {
    /// A target for a screen of `width` by `height` pixels.
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            map: ScreenMap::new(width, height, 1.0, FilterMode::Linear),
        }
    }

    /// Makes the texture again if the screen changed size; returns whether it did.
    pub fn resize(&mut self, width: f32, height: f32) -> bool {
        self.map.resize(width, height)
    }

    /// The light, for the last pass to add.
    pub fn texture(&self) -> &Texture2D {
        self.map.texture()
    }

    /// Clears the target and points what is drawn next at it, in the pixels of the scene.
    pub fn begin(&self) {
        self.map.begin();
        clear_background(BLANK);
    }
}

#[cfg(test)]
#[path = "glow.test.rs"]
mod tests;
