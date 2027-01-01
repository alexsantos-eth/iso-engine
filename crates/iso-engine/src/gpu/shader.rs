use std::fmt;

use macroquad::prelude::*;

/// Why a shader cannot be used. A game can go on without it, and look plainer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShaderError {
    /// The window draws with Metal, which does not take GLSL.
    NeedsOpenGl {
        /// The shader that was asked for.
        shader: &'static str,
    },
    /// The driver did not take it.
    Rejected {
        /// The shader that was asked for.
        shader: &'static str,
        /// What the driver says.
        reason: String,
    },
}

impl fmt::Display for ShaderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NeedsOpenGl { shader } => write!(f, "the {shader} shader needs OpenGL"),
            Self::Rejected { shader, reason } => {
                write!(f, "the {shader} shader does not compile: {reason}")
            }
        }
    }
}

impl std::error::Error for ShaderError {}

#[cfg(target_vendor = "apple")]
fn on_metal() -> bool {
    miniquad::window::apple_gfx_api() == miniquad::conf::AppleGfxApi::Metal
}

#[cfg(not(target_vendor = "apple"))]
fn on_metal() -> bool {
    false
}

/// Loads a material from GLSL, named `shader` in its errors.
pub fn load_glsl(
    shader: &'static str,
    (vertex, fragment): (&str, &str),
    params: MaterialParams,
) -> Result<Material, ShaderError> {
    if on_metal() {
        return Err(ShaderError::NeedsOpenGl { shader });
    }
    load_material(ShaderSource::Glsl { vertex, fragment }, params).map_err(|error| {
        ShaderError::Rejected {
            shader,
            reason: error.to_string(),
        }
    })
}

/// A pipeline that writes what the shader says over what was there.
pub(crate) fn opaque_pipeline() -> miniquad::PipelineParams {
    use macroquad::miniquad::{BlendFactor, BlendState, Equation};
    let replace = BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::Zero);
    miniquad::PipelineParams {
        color_blend: Some(replace),
        alpha_blend: Some(replace),
        ..Default::default()
    }
}

#[cfg(test)]
#[path = "shader.test.rs"]
mod tests;
