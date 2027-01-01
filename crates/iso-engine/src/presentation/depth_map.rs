use macroquad::prelude::*;

use super::{DepthConfig, DepthFrame, ScreenMap};
use crate::gpu::{ShaderError, load_glsl, opaque_pipeline};

/// The name the grade gives the depth map.
pub(crate) const DEPTH_MAP: &str = "DepthMap";

/// The GLSL the grade includes to read the depth map and turn it into a blur radius.
pub(crate) const GRADE_DEPTH_GLSL: &str = r#"
uniform sampler2D DepthMap;
uniform float FocusDepth;
uniform float FocalHalfHeight;
uniform float TransitionHeight;
uniform float MaxBlurRadius;

float sceneDepth(vec2 point, vec4 stored) {
    if (stored.b < 0.5) {
        return 1.0 - point.y;
    }
    float code = floor(stored.r * 255.0 + 0.5) * 256.0 + floor(stored.g * 255.0 + 0.5);
    return code / 65535.0 * 3.0 + -1.0;
}

float blurRadius(vec2 point) {
    vec4 stored = texture2D(DepthMap, point);
    if (stored.a > 0.5) {
        return 0.0;
    }
    float gap = abs(sceneDepth(point, stored) - FocusDepth);
    return smoothstep(
        FocalHalfHeight,
        FocalHalfHeight + TransitionHeight,
        gap
    ) * MaxBlurRadius;
}
"#;

const DEPTH_VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;

#ifdef GL_FRAGMENT_PRECISION_HIGH
varying highp vec2 uv;
#else
varying mediump vec2 uv;
#endif
varying vec4 bounds;
varying float pixelY;
varying float lift;
varying lowp float sharp;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    uv = texcoord;
    bounds = color0 / 255.0;
    pixelY = position.y;
    lift = normal.x;
    sharp = normal.y;
}"#;

/// The depth pass's fragment shader: alpha-tested artwork writing its depth in two bytes.
const DEPTH_FRAGMENT: &str = r#"#version 100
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
varying vec4 bounds;
varying float pixelY;
varying float lift;
varying lowp float sharp;

uniform sampler2D Texture;
uniform float ScreenHeight;

float unpack(vec2 pair) {
    float code = floor(pair.x * 255.0 + 0.5) * 256.0 + floor(pair.y * 255.0 + 0.5);
    return code / 65535.0 * 3.0 + -1.0;
}

void main() {
    float alpha = texture2D(Texture, uv).a;
    if (alpha <= 0.0 || (sharp < 0.5 && alpha < 0.5)) {
        discard;
    }
    float depth = clamp((pixelY + lift) / ScreenHeight, unpack(bounds.rg), unpack(bounds.ba));
    float code = floor(clamp((depth - -1.0) / 3.0, 0.0, 1.0) * 65535.0 + 0.5);
    float high = floor(code / 256.0);
    gl_FragColor = vec4(high / 255.0, (code - high * 256.0) / 255.0, 1.0, sharp);
}"#;

/// The material the scene is drawn with a second time, to write how far each pixel is.
pub struct DepthMaterial {
    material: Material,
}

impl DepthMaterial {
    /// Loads the material.
    pub fn load() -> Result<Self, ShaderError> {
        let params = MaterialParams {
            pipeline_params: opaque_pipeline(),
            uniforms: vec![UniformDesc::new("ScreenHeight", UniformType::Float1)],
            ..Default::default()
        };
        let material = load_glsl("depth", (DEPTH_VERTEX, DEPTH_FRAGMENT), params)?;
        Ok(Self { material })
    }
}

/// How far each pixel of the scene is.
pub struct DepthMap {
    map: ScreenMap,
}

impl DepthMap {
    /// A map for a screen of `width` by `height` pixels.
    pub fn new(width: f32, height: f32) -> Self {
        Self::with_config(width, height, &DepthConfig::DEFAULT)
    }

    /// A map of the size `config` says.
    pub fn with_config(width: f32, height: f32, config: &DepthConfig) -> Self {
        Self {
            map: ScreenMap::new(width, height, config.map_scale, FilterMode::Nearest),
        }
    }

    /// Makes the texture again if the screen changed size; returns whether it did.
    pub fn resize(&mut self, width: f32, height: f32) -> bool {
        self.map.resize(width, height)
    }

    /// The map, for a shader to read.
    pub fn texture(&self) -> &Texture2D {
        self.map.texture()
    }

    /// Clears the map and points what is drawn next at it, in the pixels of the scene.
    pub fn begin(&self, material: &DepthMaterial, frame: &DepthFrame) {
        self.map.begin();
        clear_background(BLANK);
        material
            .material
            .set_uniform("ScreenHeight", frame.height());
        gl_use_material(&material.material);
    }

    /// Goes back to Macroquad's own material.
    pub fn end(&self) {
        gl_use_default_material();
    }
}

#[cfg(test)]
#[path = "depth_map.test.rs"]
mod tests;
