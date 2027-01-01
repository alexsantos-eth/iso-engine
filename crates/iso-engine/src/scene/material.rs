use iso_engine_core::projection::ProjectionConfig;
use iso_engine_core::water::WAKE_POINTS;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams};
use macroquad::prelude::*;

use super::shader::{VERTEX, fragment};
use super::{SceneConfig, ShadingConfig};
use crate::gpu::{ShaderError, load_glsl};
use crate::lights::LightMap;

/// The name the shader gives the shadow map.
const SHADOW_MAP: &str = "ShadowMap";

/// The name it gives the map of where the light of the lamps comes from.
const LAMP_MAP: &str = "FireAim";

/// Blends colours by their alpha and leaves the texture of the scene opaque.
fn scene_pipeline() -> PipelineParams {
    PipelineParams {
        color_blend: Some(BlendState::new(
            Equation::Add,
            BlendFactor::Value(BlendValue::SourceAlpha),
            BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
        )),
        alpha_blend: Some(BlendState::new(
            Equation::Add,
            BlendFactor::Zero,
            BlendFactor::One,
        )),
        ..Default::default()
    }
}

/// The light of one frame.
#[derive(Clone, Copy)]
pub struct SceneLight<'a> {
    /// The direction towards the sun: right, left and up in the axes of the normal maps.
    pub sun: Vec3,
    /// How much moonlight there is, from 0 to 1.
    pub moon: f32,
    /// How much the sun shapes the top of the ground, from 0, flat, to 1.
    pub relief: f32,
    /// The colour of shadows, and in its alpha how much of it faces in shade take.
    pub shade: Color,
    /// The lamps that shape what faces them, or `None` when nothing is lit.
    pub lamps: Option<&'a LightMap>,
}

/// The water of one frame.
#[derive(Clone, Copy, Debug)]
pub struct SceneWater<'a> {
    /// How long it has been moving, in seconds.
    pub seconds: f32,
    /// What stirs it: the points of a [`Wake`](iso_engine_core::water::Wake).
    pub wake: &'a [[f32; 4]; WAKE_POINTS],
    /// The projection the scene is drawn with.
    pub view: ProjectionConfig,
    /// The elevation of the surface, in blocks.
    pub level: f64,
}

/// Shades sprites with their normal maps and paints the water, in one material for the whole scene.
pub struct SceneMaterial {
    material: Material,
    light: ShadingConfig,
}

impl SceneMaterial {
    /// Loads the shader with the look of `config`; baked shadows are read from `shadow_map`.
    pub fn load(config: SceneConfig, shadow_map: &Texture2D) -> Result<Self, ShaderError> {
        let uniforms = [
            ("PageUV", UniformType::Float2),
            ("Sun", UniformType::Float4),
            ("ScreenSize", UniformType::Float2),
            ("FireOn", UniformType::Float1),
            ("Relief", UniformType::Float1),
            ("Moon", UniformType::Float1),
            ("Shade", UniformType::Float4),
            ("Time", UniformType::Float1),
            ("Plane", UniformType::Float4),
        ]
        .map(|(name, kind)| UniformDesc::new(name, kind));
        let mut uniforms = uniforms.to_vec();
        uniforms.push(UniformDesc::new("Wake", UniformType::Float4).array(WAKE_POINTS));
        let params = MaterialParams {
            pipeline_params: scene_pipeline(),
            textures: vec![SHADOW_MAP.to_owned(), LAMP_MAP.to_owned()],
            uniforms,
        };
        let material = load_glsl("scene", (VERTEX, &fragment(&config)), params)?;
        material.set_texture(SHADOW_MAP, shadow_map.weak_clone());
        material.set_uniform("PageUV", vec2(1.0, 1.0));
        Ok(Self {
            material,
            light: config.light,
        })
    }

    /// Says how much of its texture each page of the atlas takes, when several share one.
    pub fn set_page_uv(&self, page: (f32, f32)) {
        self.material.set_uniform("PageUV", vec2(page.0, page.1));
    }

    /// Sets the light of the frame, which fills a screen of `screen` pixels.
    pub fn set_light(&self, light: &SceneLight, screen: (f32, f32)) {
        let set = |name, value: f32| self.material.set_uniform(name, value);
        let shade = light.shade;
        self.material.set_uniform("Sun", self.light.sun(light.sun));
        self.material
            .set_uniform("Shade", vec4(shade.r, shade.g, shade.b, shade.a));
        self.material
            .set_uniform("ScreenSize", vec2(screen.0, screen.1));
        set("Relief", light.relief);
        set("Moon", light.moon);
        set("FireOn", if light.lamps.is_some() { 1.0 } else { 0.0 });
        if let Some(lamps) = light.lamps {
            self.material
                .set_texture(LAMP_MAP, lamps.aim().weak_clone());
        }
    }

    /// Sets the water of the frame.
    pub fn set_water(&self, water: &SceneWater) {
        let view = water.view;
        let step = view.elevation_step.unwrap_or(view.tile_height / 2.0);
        let plane = vec4(
            view.origin_x as f32,
            (view.origin_y - water.level * step) as f32,
            (view.tile_width / 2.0) as f32,
            (view.tile_height / 2.0) as f32,
        );
        self.material.set_uniform("Time", water.seconds);
        self.material.set_uniform("Plane", plane);
        let wake = water.wake.map(Vec4::from_array);
        self.material.set_uniform_array("Wake", &wake[..]);
    }

    /// The material, to give to [`draw_sorted`](crate::sprites::draw_sorted).
    pub fn material(&self) -> &Material {
        &self.material
    }
}

impl ShadingConfig {
    /// The direction towards the sun in `xyz` and its strength in `w`, so that a high sun leaves the ground as painted.
    pub fn sun(&self, toward: Vec3) -> Vec4 {
        let direction = toward.try_normalize().unwrap_or(Vec3::Z);
        let gain = (1.0 - self.ambient) / direction.z.max(self.sun_floor);
        direction.extend(gain)
    }
}

#[cfg(test)]
#[path = "material.test.rs"]
mod tests;
