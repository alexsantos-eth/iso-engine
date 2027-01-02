use macroquad::miniquad::{
    MipmapFilterMode, TextureAccess, TextureFormat, TextureKind, TextureParams, TextureSource,
    TextureWrap,
};
use macroquad::prelude::{FilterMode, Image, Texture2D};

/// A texture of alpha alone, a quarter of the size of one with colours. Only its alpha is the same on the web.
pub struct AlphaTexture {
    texture: Texture2D,
    size: (u32, u32),
}

impl AlphaTexture {
    /// A texture of `width` by `height` texels, read smoothly. It needs the window to be open.
    pub fn new(width: u32, height: u32) -> Self {
        let params = TextureParams {
            kind: TextureKind::Texture2D,
            format: TextureFormat::Alpha,
            wrap: TextureWrap::Clamp,
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            mipmap_filter: MipmapFilterMode::None,
            width,
            height,
            allocate_mipmaps: false,
            sample_count: 1,
        };
        Self {
            texture: Texture2D::from_miniquad_texture(new_texture(params)),
            size: (width, height),
        }
    }

    /// The texture, to draw with or to give to a material.
    pub fn texture(&self) -> &Texture2D {
        &self.texture
    }

    /// Writes `alpha`, row by row, at a corner. What does not fit, or has another `size`, is not written.
    pub fn write(&self, at: (u32, u32), size: (u32, u32), alpha: &[u8]) -> bool {
        let fits = at.0 + size.0 <= self.size.0 && at.1 + size.1 <= self.size.1;
        if !fits || size.0 * size.1 == 0 || alpha.len() != (size.0 * size.1) as usize {
            return false;
        }
        let image = Image {
            bytes: alpha.to_vec(),
            width: size.0 as u16,
            height: size.1 as u16,
        };
        self.texture.update_part(
            &image,
            at.0 as i32,
            at.1 as i32,
            size.0 as i32,
            size.1 as i32,
        );
        true
    }
}

/// Makes a texture Macroquad has no safe function for. The only unsafe call of the engine.
#[expect(
    unsafe_code,
    reason = "Macroquad only reaches its graphics context through an unsafe function"
)]
fn new_texture(params: TextureParams) -> macroquad::miniquad::TextureId {
    let context = unsafe { macroquad::window::get_internal_gl() };
    context
        .quad_context
        .new_texture(TextureAccess::Static, TextureSource::Empty, params)
}

#[cfg(test)]
#[path = "alpha.test.rs"]
mod tests;
