use std::rc::Rc;

use iso_engine_core::grid::WorldCoord;
use iso_engine_core::maker::CellDressing;
use iso_engine_core::terrain::{
    Material, TerrainColumn, connection_mask, corner_mask, is_wide_road, narrow_road_mask,
    stairs_direction,
};
use iso_engine_core::water::WaterCell;

use crate::sprites::ShadeLattice;

/// What the blocks need to know of the land of a game.
pub trait BlockWorld {
    /// The materials of the game.
    type Material: Material;

    /// A column, or `None` if it is not loaded.
    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn<Self::Material>>;

    /// The water on a cell, or `None` if it is dry. Water without it is drawn as plain blocks.
    fn water_at(&self, _cell: WorldCoord) -> Option<WaterCell> {
        None
    }

    /// The colour and the top chosen by hand for a cell, such as in an [editor](crate::maker).
    fn dressing_at(&self, _cell: WorldCoord) -> CellDressing {
        CellDressing::default()
    }

    /// The shadows on the stairs of a cell, such as those of the [baked shadows](crate::shadows).
    fn shade_on_stairs(&self, _cell: WorldCoord) -> Option<Rc<ShadeLattice>> {
        None
    }
}

/// How a cell of road joins the ones beside it. In the masks bit `1` is +x, `2` +y, `4` −x and `8` −y.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoadShape {
    /// The sides with road.
    pub sides: u8,
    /// Whether the cell is part of a road two cells wide.
    pub wide: bool,
    /// For a wide road, the sides where a road one cell wide joins it.
    pub narrow: u8,
}

/// A block about to be drawn, and the land around it.
pub struct BlockPlace<'a, W: BlockWorld> {
    /// The land.
    pub world: &'a W,
    /// The column the block belongs to.
    pub column: TerrainColumn<W::Material>,
    /// What the block is made of.
    pub material: W::Material,
    /// Whether it is the top of its column.
    pub on_top: bool,
}

impl<W: BlockWorld> BlockPlace<'_, W> {
    /// The cell of its column.
    pub fn cell(&self) -> WorldCoord {
        self.column.coord
    }

    /// The colour and the top chosen by hand for its column.
    pub fn dressing(&self) -> CellDressing {
        self.world.dressing_at(self.cell())
    }

    fn surface_at(&self, cell: WorldCoord) -> Option<W::Material> {
        self.world.column_at(cell).map(|column| column.surface)
    }

    /// How the road on top of the column joins the ones beside it.
    pub fn road(&self) -> RoadShape {
        let at = |cell| self.surface_at(cell);
        let wide = is_wide_road(self.cell(), at);
        RoadShape {
            sides: connection_mask(self.cell(), at),
            wide,
            narrow: if wide {
                narrow_road_mask(self.cell(), at)
            } else {
                0
            },
        }
    }

    /// The side the stairs on top of the column climb towards, or `None` if no road leads to them from below.
    pub fn climbs(&self) -> Option<WorldCoord> {
        stairs_direction(self.cell(), self.column.elevation, |cell| {
            let column = self.world.column_at(cell)?;
            Some((column.surface, column.elevation))
        })
    }

    /// The corners of the column that touch `material` at its own level, as [`corner_mask`] gives them.
    pub fn corners_touching(&self, material: W::Material) -> u8 {
        corner_mask(self.cell(), |cell| {
            self.world.column_at(cell).is_some_and(|column| {
                column.surface == material && column.elevation == self.column.elevation
            })
        })
    }
}

#[cfg(test)]
#[path = "place.test.rs"]
pub(super) mod tests;
