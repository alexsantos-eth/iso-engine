use std::collections::HashMap;

use iso_engine_core::assets::{AssetManifest, InkBox, SpriteFrame, artwork_key};
use iso_engine_core::lighting::Silhouette;
use macroquad::prelude::Image;

/// Texels of the atlas in one texel of a mask, along each side.
pub const MASK_SCALE: u32 = 4;

/// The outline of every sprite of an atlas, for the shadows of what has no volume and for those it receives.
pub struct SilhouetteMasks {
    scale: f64,
    width: u32,
    height: u32,
    /// Coverage of each texel, row by row.
    alpha: Vec<u8>,
    /// The frame of each sprite, in texels of the atlas.
    frames: Vec<SpriteFrame>,
    /// Where each sprite goes around the ground it stands on.
    inks: Vec<Option<InkBox>>,
    /// The index of each sprite by [`artwork_key`].
    by_artwork: HashMap<String, u32>,
}

impl SilhouetteMasks {
    /// The outlines of the sprites `manifest` places on the first page of the atlas, painted in `page`.
    pub fn new(page: &Image, manifest: &AssetManifest) -> Self {
        Self::with_scale(page, manifest, MASK_SCALE)
    }

    /// [`new`](Self::new) with one texel for each `scale` by `scale` of the page.
    pub fn with_scale(page: &Image, manifest: &AssetManifest, scale: u32) -> Self {
        let scale = scale.max(1);
        let (page_width, page_height) = (u32::from(page.width), u32::from(page.height));
        let (width, height) = (page_width.div_ceil(scale), page_height.div_ceil(scale));
        let mut totals = vec![0u32; (width * height) as usize];
        let mut counts = vec![0u32; (width * height) as usize];
        let pixels = page.get_image_data();
        for y in 0..page_height {
            let row = y * page_width;
            let target = (y / scale) * width;
            for x in 0..page_width {
                let at = (target + x / scale) as usize;
                totals[at] += u32::from(pixels[(row + x) as usize][3]);
                counts[at] += 1;
            }
        }
        let alpha = totals
            .iter()
            .zip(&counts)
            .map(|(&total, &count)| total.checked_div(count).unwrap_or(0) as u8)
            .collect();

        let mut frames = Vec::new();
        let mut inks = Vec::new();
        let mut by_artwork = HashMap::new();
        for entry in &manifest.entries {
            if entry.texture.is_some() || entry.sheet.is_some() {
                continue;
            }
            let Some(frame) = entry.primary_frame() else {
                continue;
            };
            by_artwork.insert(artwork_key(&entry.source).to_owned(), frames.len() as u32);
            frames.push(frame);
            inks.push(entry.ink);
        }
        Self {
            scale: f64::from(scale),
            width,
            height,
            alpha,
            frames,
            inks,
            by_artwork,
        }
    }

    /// The index of the sprite called `source`.
    pub fn index_of(&self, source: &str) -> Option<u32> {
        self.by_artwork.get(artwork_key(source)).copied()
    }

    /// Where the sprite called `source` goes around the ground it stands on.
    pub fn ink_of(&self, source: &str) -> Option<InkBox> {
        self.inks[self.index_of(source)? as usize]
    }

    /// The outline of a sprite, by its index.
    pub fn silhouette_of(&self, index: u32) -> Option<Silhouette<'_>> {
        let frame = self.frames.get(index as usize)?;
        Some(Silhouette {
            alpha: &self.alpha,
            stride: self.width,
            rows: self.height,
            left: f64::from(frame.x) / self.scale,
            top: f64::from(frame.y) / self.scale,
            right: f64::from(frame.x + frame.width.saturating_sub(1)) / self.scale,
            bottom: f64::from(frame.y + frame.height.saturating_sub(1)) / self.scale,
        })
    }
}

#[cfg(test)]
#[path = "masks.test.rs"]
mod tests;
