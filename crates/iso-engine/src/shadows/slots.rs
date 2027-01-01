use iso_engine_core::grid::ChunkCoord;
use iso_engine_core::lighting::chunk_map_area_with;

use super::BakedShadowConfig;

/// Where each map goes in the atlas: a square of chunks, and a strip of fire shadows under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct AtlasLayout {
    config: BakedShadowConfig,
}

impl AtlasLayout {
    pub(super) const fn new(config: BakedShadowConfig) -> Self {
        Self { config }
    }

    /// The side of a chunk's map, margin included, in texels.
    pub(super) const fn slot_texels(&self) -> u32 {
        (self.config.grid.size() + 2 * self.config.margin) as u32 * self.config.pixels_per_tile
    }

    /// How many maps fit.
    pub(super) const fn slots(&self) -> usize {
        self.config.chunks()
    }

    /// How many fire shadows fit in the strip.
    pub(super) const fn fire_slots(&self) -> usize {
        (self.width() / self.config.fire.slot_texels) as usize
    }

    /// The width of the atlas, and the height of its square of maps, in texels.
    pub(super) const fn width(&self) -> u32 {
        self.slot_texels() * self.config.slots_across
    }

    /// The height of the atlas, strip included, in texels.
    pub(super) const fn height(&self) -> u32 {
        self.width() + self.config.fire.slot_texels
    }

    /// The corner of a map, in texels.
    pub(super) const fn slot_origin(&self, slot: usize) -> (u32, u32) {
        let slot = slot as u32 % (self.config.slots_across * self.config.slots_across);
        (
            slot % self.config.slots_across * self.slot_texels(),
            slot / self.config.slots_across * self.slot_texels(),
        )
    }

    /// The corner of a fire shadow, in texels.
    pub(super) const fn fire_origin(&self, slot: usize) -> (u32, u32) {
        (slot as u32 * self.config.fire.slot_texels, self.width())
    }

    /// The square of texels of the column at `(x, y)` inside the map of `chunk`.
    pub(super) fn square(&self, chunk: ChunkCoord, x: i32, y: i32) -> Option<(u32, u32)> {
        let config = &self.config;
        chunk_map_area_with(config.grid, chunk, config.margin).square_of(
            x,
            y,
            config.pixels_per_tile,
        )
    }

    /// The texture coordinate of a point `texel` away from `origin`.
    pub(super) fn uv(&self, origin: (u32, u32), texel: (f64, f64)) -> (f32, f32) {
        (
            ((f64::from(origin.0) + texel.0) / f64::from(self.width())) as f32,
            ((f64::from(origin.1) + texel.1) / f64::from(self.height())) as f32,
        )
    }
}

/// Which chunk is in which slot, and which one leaves when they are all taken.
pub(super) struct SlotMap {
    /// What each slot holds: the chunk, and when it was last wanted.
    held: Vec<Option<(ChunkCoord, u64)>>,
    /// Counts uses, not frames: only their order matters.
    clock: u64,
}

impl SlotMap {
    pub(super) fn new(slots: usize) -> Self {
        Self {
            held: vec![None; slots],
            clock: 0,
        }
    }

    /// The slot of `chunk`, without counting it as a use.
    pub(super) fn slot_of(&self, chunk: ChunkCoord) -> Option<usize> {
        self.held
            .iter()
            .position(|held| matches!(held, Some((held, _)) if *held == chunk))
    }

    /// Counts a use of `chunk`, if it has a slot.
    pub(super) fn touch(&mut self, chunk: ChunkCoord) {
        if let Some(slot) = self.slot_of(chunk) {
            self.hold(slot, chunk);
        }
    }

    /// Gives `chunk` a slot: its own, a free one, or that of the chunk wanted longest ago, which it returns.
    pub(super) fn claim(&mut self, chunk: ChunkCoord) -> (usize, Option<ChunkCoord>) {
        let own = self
            .slot_of(chunk)
            .or_else(|| self.held.iter().position(Option::is_none));
        if let Some(slot) = own {
            self.hold(slot, chunk);
            return (slot, None);
        }
        let slot = (0..self.held.len())
            .min_by_key(|slot| self.held[*slot].map_or(0, |(_, used)| used))
            .unwrap_or(0);
        let turned_out = self.held[slot].map(|(chunk, _)| chunk);
        self.hold(slot, chunk);
        (slot, turned_out)
    }

    /// Frees the slot of `chunk`.
    pub(super) fn release(&mut self, chunk: ChunkCoord) {
        if let Some(slot) = self.slot_of(chunk) {
            self.held[slot] = None;
        }
    }

    fn hold(&mut self, slot: usize, chunk: ChunkCoord) {
        self.clock += 1;
        self.held[slot] = Some((chunk, self.clock));
    }
}

#[cfg(test)]
#[path = "slots.test.rs"]
mod tests;
