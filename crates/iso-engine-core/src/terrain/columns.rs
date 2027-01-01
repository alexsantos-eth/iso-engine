use super::material::{Material, MaterialKind, TerrainMaterial};
use crate::grid::WorldCoord;

/// Top of one terrain column. Elevation zero is the sea-level shore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerrainColumn<M = TerrainMaterial> {
    /// Where the column is.
    pub coord: WorldCoord,
    /// Height of its top block.
    pub elevation: i32,
    /// What its top block is made of.
    pub surface: M,
    /// Whether characters can walk on it.
    pub walkable: bool,
}

impl<M: Material> TerrainColumn<M> {
    /// A column topped with `surface`, walkable unless it is liquid.
    pub fn new(coord: WorldCoord, elevation: i32, surface: M) -> Self {
        Self {
            coord,
            elevation,
            surface,
            walkable: surface.kind() != MaterialKind::Liquid,
        }
    }

    /// Material at a filled level; blocks below a dry surface support its top.
    pub fn material_at(self, level: i32) -> Option<M> {
        if level > self.elevation {
            None
        } else if level == self.elevation {
            Some(self.surface)
        } else {
            Some(self.surface.below())
        }
    }

    /// Blocks from the chosen floor through the top, inclusive, bottom first.
    pub fn blocks_from(self, floor: i32) -> impl Iterator<Item = TerrainBlock<M>> {
        (floor..=self.elevation).map(move |level| TerrainBlock {
            coord: self.coord,
            elevation: level,
            material: self.material_at(level).expect("level is inside column"),
        })
    }
}

/// One block of a column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TerrainBlock<M = TerrainMaterial> {
    /// The column it belongs to.
    pub coord: WorldCoord,
    /// Its height.
    pub elevation: i32,
    /// What it is made of.
    pub material: M,
}

#[cfg(test)]
#[path = "columns.test.rs"]
mod tests;
