use iso_engine_core::footprint::Footprint;
use iso_engine_core::grid::{ChunkCoord, WorldCoord};
use iso_engine_core::terrain::{Material, TerrainColumn};

/// Something that stands on the ground, casts a shadow and receives those of others.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StandingSprite<'a> {
    /// The name of its artwork in the atlas.
    pub source: &'a str,
    /// The cell it is anchored on.
    pub cell: WorldCoord,
    /// The cells it covers from there.
    pub footprint: Footprint,
    /// The level it stands on, in blocks.
    pub elevation: f64,
}

/// What the shadows need to know of the world of a game.
pub trait ShadowWorld {
    /// What its ground is made of.
    type Material: Material;

    /// The columns of `chunk`, always in the same order, or `None` when it is not loaded.
    fn columns(&self, chunk: ChunkCoord) -> Option<&[TerrainColumn<Self::Material>]>;

    /// The column at `cell`, or `None` when its chunk is not loaded.
    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn<Self::Material>>;

    /// What stands in `chunk`, always in the same order.
    fn standing(&self, chunk: ChunkCoord) -> impl Iterator<Item = StandingSprite<'_>>;

    /// Whether `chunk` is loaded. Its shadows are forgotten when it is not.
    fn is_loaded(&self, chunk: ChunkCoord) -> bool {
        self.columns(chunk).is_some()
    }

    /// Whether `chunk` is ready to be drawn, and so to be baked.
    fn is_shown(&self, chunk: ChunkCoord) -> bool {
        self.is_loaded(chunk)
    }

    /// The artwork of the stairs that climb towards `up`, if stairs are drawn as sprites.
    fn stairs_source(&self, _up: WorldCoord) -> Option<&str> {
        None
    }
}

/// The level of the ground at a cell of `world`.
pub(super) fn level_at<W: ShadowWorld>(world: &W, x: i32, y: i32) -> Option<f64> {
    world
        .column_at(WorldCoord { x, y })
        .map(|column| f64::from(column.elevation))
}

#[cfg(test)]
#[path = "world.test.rs"]
pub(super) mod tests;
