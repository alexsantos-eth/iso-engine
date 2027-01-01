use macroquad::prelude::*;

use super::{FrameLook, GradeMaterial};

/// The size of a texture for a screen of `width` by `height` pixels: whole, and never zero.
pub fn render_target_size(width: f32, height: f32) -> (u32, u32) {
    let dimension = |value: f32| {
        if !value.is_finite() {
            return 1;
        }
        value.max(1.0).ceil().min(u32::MAX as f32) as u32
    };
    (dimension(width), dimension(height))
}

fn scene_camera(width: f32, height: f32) -> Camera2D {
    Camera2D::from_display_rect(Rect::new(0.0, 0.0, width, height))
}

fn present_params(width: f32, height: f32) -> DrawTextureParams {
    DrawTextureParams {
        dest_size: Some(vec2(width, height)),
        flip_y: true,
        ..Default::default()
    }
}

/// A texture as large as the screen, or a share of it, that is drawn on in the screen's pixels.
pub(crate) struct ScreenMap {
    target: RenderTarget,
    size: (u32, u32),
    scale: f32,
    filter: FilterMode,
}

impl ScreenMap {
    /// A map for a screen of `width` by `height` pixels, `scale` times its size.
    pub(crate) fn new(width: f32, height: f32, scale: f32, filter: FilterMode) -> Self {
        let size = render_target_size(width * scale, height * scale);
        let target = render_target(size.0, size.1);
        target.texture.set_filter(filter);
        Self {
            target,
            size,
            scale,
            filter,
        }
    }

    /// Makes the texture again if the screen changed size; returns whether it did.
    pub(crate) fn resize(&mut self, width: f32, height: f32) -> bool {
        if render_target_size(width * self.scale, height * self.scale) == self.size {
            return false;
        }
        *self = Self::new(width, height, self.scale, self.filter);
        true
    }

    /// Points what is drawn next at the texture, over what it holds.
    pub(crate) fn begin(&self) {
        let mut camera = scene_camera(screen_width(), screen_height());
        camera.render_target = Some(self.target.clone());
        set_camera(&camera);
    }

    /// What was drawn.
    pub(crate) fn texture(&self) -> &Texture2D {
        &self.target.texture
    }

    /// The width and the height of one of its texels, as a share of the map.
    fn texel(&self) -> Vec2 {
        vec2(1.0 / self.size.0 as f32, 1.0 / self.size.1 as f32)
    }
}

/// Where the world is drawn before it reaches the screen.
pub struct SceneTarget {
    map: ScreenMap,
}

impl SceneTarget {
    /// A target for a screen of `width` by `height` pixels.
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            map: ScreenMap::new(width, height, 1.0, FilterMode::Nearest),
        }
    }

    /// Makes the texture again if the screen changed size; returns whether it did.
    pub fn resize(&mut self, width: f32, height: f32) -> bool {
        self.map.resize(width, height)
    }

    /// Points what is drawn next at the target. Clear it yourself: it keeps the last frame.
    pub fn begin(&self) {
        self.map.begin();
    }

    /// The scene drawn so far.
    pub fn texture(&self) -> &Texture2D {
        self.map.texture()
    }

    /// Goes back to the screen and draws the scene on it with `material`, or as it is without one.
    pub fn present(&self, material: Option<&GradeMaterial>, look: &FrameLook<'_>) {
        set_default_camera();
        if let Some(material) = material {
            material.bind(look, self.map.texel());
        }
        draw_texture_ex(
            self.map.texture(),
            0.0,
            0.0,
            WHITE,
            present_params(screen_width(), screen_height()),
        );
        if material.is_some() {
            gl_use_default_material();
        }
    }
}

#[cfg(test)]
#[path = "target.test.rs"]
mod tests;
