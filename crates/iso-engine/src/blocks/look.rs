use iso_engine_core::assets::{InkBox, SpriteFrame};
use iso_engine_core::grid::WorldCoord;
use iso_engine_core::maker::CellDressing;
use iso_engine_core::terrain::Material;
use macroquad::prelude::{Color, WHITE};

use super::{BlockPlace, BlockWorld};
use crate::sprites::SpriteAtlas;

/// The artwork of a block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockArt {
    /// Where it is in the atlas.
    pub frame: SpriteFrame,
    /// Where it goes around the middle of the cell, half a tile over the bottom of the block.
    pub ink: InkBox,
}

impl BlockArt {
    /// The artwork called `source`, or `None` if the atlas lacks it or nobody measured it.
    pub fn find(atlas: &SpriteAtlas, source: &str) -> Option<Self> {
        let asset = atlas.asset(source)?;
        Some(Self {
            frame: asset.frame,
            ink: asset.ink?,
        })
    }
}

/// A softer material that takes some corners of a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blend<M> {
    /// The softer material.
    pub fringe: M,
    /// How many corners of the block touch it.
    pub corners: u32,
}

/// What a block is drawn with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockPick<M> {
    /// Its artwork.
    pub art: BlockArt,
    /// The material its artwork blends into, whose tint it takes in part.
    pub blend: Option<Blend<M>>,
    /// A patch of another material laid over it.
    pub patch: Option<(BlockArt, M)>,
}

impl<M> From<BlockArt> for BlockPick<M> {
    fn from(art: BlockArt) -> Self {
        Self {
            art,
            blend: None,
            patch: None,
        }
    }
}

/// How the blocks of a game look. [`BlockSet`](super::BlockSet) is one ready to use.
pub trait BlockLook {
    /// The materials it dresses.
    type Material: Material;

    /// What to draw a block with, or `None` to leave it out.
    fn pick<W: BlockWorld<Material = Self::Material>>(
        &self,
        place: &BlockPlace<'_, W>,
    ) -> Option<BlockPick<Self::Material>>;

    /// The colour the artwork of `material` is multiplied by on a cell.
    fn tint(&self, _material: Self::Material, _cell: WorldCoord) -> Color {
        WHITE
    }

    /// The same for a cell that was dressed by hand, which has a colour of its own if `dressing.tint` says one.
    fn tint_dressed(
        &self,
        material: Self::Material,
        cell: WorldCoord,
        _dressing: CellDressing,
    ) -> Color {
        self.tint(material, cell)
    }

    /// How far its artwork reaches over and under the middle of a cell, in widths of a tile.
    fn reach(&self) -> (f64, f64) {
        (1.0, 1.0)
    }
}

#[cfg(test)]
#[path = "look.test.rs"]
mod tests;
