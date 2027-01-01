use iso_engine_core::grid::ChunkCoord;
use iso_engine_core::lighting::{PatchCopy, ShadowMap, ShadowStamp};
use macroquad::prelude::Texture2D;

use super::slots::{AtlasLayout, SlotMap};
use crate::gpu::AlphaTexture;

/// One texture with the maps of the chunks on screen and the shadows of the fires.
pub(super) struct ShadowAtlas {
    texture: AlphaTexture,
    pub(super) layout: AtlasLayout,
    slots: SlotMap,
}

impl ShadowAtlas {
    /// An atlas with no maps. It needs the window to be open.
    pub(super) fn new(layout: AtlasLayout) -> Self {
        Self {
            texture: AlphaTexture::new(layout.width(), layout.height()),
            layout,
            slots: SlotMap::new(layout.slots()),
        }
    }

    pub(super) fn texture(&self) -> &Texture2D {
        self.texture.texture()
    }

    /// Sends `rows` rows of `map` from row `from`, and returns the chunk that lost its slot to `chunk`.
    pub(super) fn put_rows(
        &mut self,
        chunk: ChunkCoord,
        map: &ShadowMap,
        from: u32,
        rows: u32,
    ) -> Option<ChunkCoord> {
        let side = self.layout.slot_texels();
        let rows = rows.min(side.saturating_sub(from));
        let band = (from * side) as usize..((from + rows) * side) as usize;
        let (slot, turned_out) = self.slots.claim(chunk);
        let (x, y) = self.layout.slot_origin(slot);
        if let Some(band) = map.alpha.get(band) {
            self.texture.write((x, y + from), (side, rows), band);
        }
        turned_out
    }

    /// Sends a patch of the map of `chunk`, if it is in the atlas.
    pub(super) fn put_patch(&mut self, chunk: ChunkCoord, copy: &PatchCopy) {
        let Some(slot) = self.slots.slot_of(chunk) else {
            return;
        };
        let (x, y) = self.layout.slot_origin(slot);
        let at = (x + copy.x, y + copy.y);
        self.texture
            .write(at, (copy.width, copy.height), &copy.alpha);
    }

    /// Sends the shadow of a fire to `slot` of the strip.
    pub(super) fn put_fire(&mut self, slot: usize, stamp: &ShadowStamp) {
        let at = self.layout.fire_origin(slot);
        self.texture
            .write(at, (stamp.width, stamp.height), &stamp.alpha);
    }

    /// Counts a use of the map of `chunk`, so that it is not the next to leave.
    pub(super) fn touch(&mut self, chunk: ChunkCoord) {
        self.slots.touch(chunk);
    }

    /// Frees the slot of `chunk`.
    pub(super) fn release(&mut self, chunk: ChunkCoord) {
        self.slots.release(chunk);
    }

    /// The corner of the map of `chunk`, in texels, if it is in the atlas.
    pub(super) fn origin_of(&self, chunk: ChunkCoord) -> Option<(u32, u32)> {
        let slot = self.slots.slot_of(chunk)?;
        Some(self.layout.slot_origin(slot))
    }

    pub(super) fn holds(&self, chunk: ChunkCoord) -> bool {
        self.slots.slot_of(chunk).is_some()
    }
}

#[cfg(test)]
#[path = "atlas.test.rs"]
mod tests;
