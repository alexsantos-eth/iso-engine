use iso_engine_core::assets::AssetManifest;
use iso_engine_core::lighting::ShadowVolumes;
use macroquad::prelude::{Image, Texture2D};

use crate::shadows::SilhouetteMasks;
use crate::sprites::{SpriteAtlas, SpriteConfig};

/// The pictures of a game, and what the engine measures of them.
pub struct Artwork<L> {
    /// The atlas.
    pub atlas: SpriteAtlas,
    /// How the blocks of the ground look.
    pub look: L,
    /// The outlines that throw shadows.
    pub masks: SilhouetteMasks,
    /// The solid shapes of what has one, for better shadows than an outline gives.
    pub volumes: ShadowVolumes,
}

impl<L> Artwork<L> {
    /// The artwork of an atlas of one page; `look` chooses from it the blocks of the ground.
    pub fn new(
        page: &Image,
        manifest: &AssetManifest,
        look: impl FnOnce(&SpriteAtlas) -> L,
    ) -> Self {
        Self::with_config(SpriteConfig::DEFAULT, page, manifest, look)
    }

    /// [`new`](Self::new) with the values of `config`.
    pub fn with_config(
        config: SpriteConfig,
        page: &Image,
        manifest: &AssetManifest,
        look: impl FnOnce(&SpriteAtlas) -> L,
    ) -> Self {
        let texture = Texture2D::from_image(page);
        let (pages, origins) = (vec![texture], vec![(0, 0)]);
        let mut atlas = SpriteAtlas::with_config(config, pages, origins, Vec::new(), manifest);
        let (width, height) = (u32::from(page.width), u32::from(page.height));
        atlas.measure_cover(width, height, &page.bytes);
        Self {
            look: look(&atlas),
            atlas,
            masks: SilhouetteMasks::new(page, manifest),
            volumes: ShadowVolumes::new([]),
        }
    }

    /// The same artwork, with the solid shapes of what throws shadows.
    pub fn with_volumes(self, volumes: ShadowVolumes) -> Self {
        Self { volumes, ..self }
    }
}

#[cfg(test)]
#[path = "artwork.test.rs"]
pub(super) mod tests;
