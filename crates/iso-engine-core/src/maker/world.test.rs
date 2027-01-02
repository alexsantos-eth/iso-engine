use super::*;
use crate::building::level_ground;
use crate::footprint::{Footprint, FootprintAxis};
use crate::terrain::{BasicMaterial, flat_chunk};
use crate::world::TerrainWorld;

pub const fn at(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

/// Blueprint 0 is a post on one cell; 1 and 2 are a bench along x and along y.
pub type Thing = (usize, WorldCoord);

fn cells((blueprint, cell): Thing) -> Vec<WorldCoord> {
    let (length, axis) = match blueprint {
        0 => (1, FootprintAxis::X),
        1 => (2, FootprintAxis::X),
        _ => (2, FootprintAxis::Y),
    };
    Footprint::new(length, 1, axis).cells(cell)
}

/// Two flat chunks side by side, at the level 1.
pub struct Table {
    pub ground: TerrainWorld,
    pub things: Vec<Thing>,
    pub dressing: Dressing,
}

impl Table {
    pub fn new() -> Self {
        let mut ground = TerrainWorld::new(crate::grid::ChunkGrid::DEFAULT);
        for cx in 0..2 {
            let chunk = ChunkCoord { cx, cy: 0 };
            ground.load_chunk(chunk, flat_chunk(chunk, 1, BasicMaterial::Cover));
        }
        Self {
            ground,
            things: Vec::new(),
            dressing: Dressing::default(),
        }
    }

    /// The level of `cell` and what it is made of.
    pub fn ground_at(&self, cell: WorldCoord) -> (i32, BasicMaterial) {
        let column = self.column_at(cell).expect("it is on the table");
        (column.elevation, column.surface)
    }
}

impl EditableWorld for Table {
    type Material = BasicMaterial;
    type Entity = Thing;

    fn chunk_of(&self, cell: WorldCoord) -> ChunkCoord {
        self.ground.grid().chunk_of(cell)
    }

    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn> {
        self.ground.column_at(cell).copied()
    }

    fn edit_column(&mut self, cell: WorldCoord, elevation: i32, surface: BasicMaterial) -> bool {
        self.ground.edit_column(cell, elevation, surface).is_ok()
    }

    fn blueprint_count(&self) -> usize {
        3
    }

    fn turned(&self, blueprint: usize) -> Option<usize> {
        [None, Some(2), Some(1)][blueprint]
    }

    fn place(&mut self, blueprint: usize, cell: WorldCoord) -> bool {
        let wanted = cells((blueprint, cell));
        let is_free = wanted.iter().all(|&cell| self.anchor_at(cell).is_none());
        let fits = is_free && level_ground(&wanted, |cell| self.column_at(cell)).is_some();
        if fits {
            self.things.push((blueprint, cell));
        }
        fits
    }

    fn anchor_at(&self, cell: WorldCoord) -> Option<WorldCoord> {
        let found = self.things.iter().find(|&&it| cells(it).contains(&cell));
        found.map(|(_, anchor)| *anchor)
    }

    fn erase(&mut self, anchor: WorldCoord) -> bool {
        let before = self.things.len();
        self.things.retain(|(_, cell)| *cell != anchor);
        self.things.len() < before
    }

    fn dressing(&self) -> &Dressing {
        &self.dressing
    }

    fn dressing_mut(&mut self) -> &mut Dressing {
        &mut self.dressing
    }

    fn contents(&self, chunk: ChunkCoord) -> Option<PlacedChunk<Thing, BasicMaterial>> {
        let columns = self.ground.chunk(chunk)?.to_vec();
        let here = |it: &&Thing| self.chunk_of(it.1) == chunk;
        Some(PlacedChunk {
            columns,
            entities: self.things.iter().filter(here).copied().collect(),
        })
    }

    fn put_back(&mut self, chunk: ChunkCoord, contents: PlacedChunk<Thing, BasicMaterial>) -> bool {
        let grid = self.ground.grid();
        self.things
            .retain(|(_, cell)| grid.chunk_of(*cell) != chunk);
        self.things.extend(contents.entities);
        self.ground.replace_columns(chunk, contents.columns)
    }
}

#[test]
fn a_world_turns_nothing_unless_it_says_how() {
    struct Bare(Table);
    impl EditableWorld for Bare {
        type Material = BasicMaterial;
        type Entity = Thing;
        fn chunk_of(&self, cell: WorldCoord) -> ChunkCoord {
            self.0.chunk_of(cell)
        }
        fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn> {
            self.0.column_at(cell)
        }
        fn edit_column(&mut self, _: WorldCoord, _: i32, _: BasicMaterial) -> bool {
            false
        }
        fn blueprint_count(&self) -> usize {
            1
        }
        fn place(&mut self, _: usize, _: WorldCoord) -> bool {
            false
        }
        fn anchor_at(&self, _: WorldCoord) -> Option<WorldCoord> {
            None
        }
        fn erase(&mut self, _: WorldCoord) -> bool {
            false
        }
        fn dressing(&self) -> &Dressing {
            &self.0.dressing
        }
        fn dressing_mut(&mut self) -> &mut Dressing {
            &mut self.0.dressing
        }
        fn contents(&self, _: ChunkCoord) -> Option<PlacedChunk<Thing, BasicMaterial>> {
            None
        }
        fn put_back(&mut self, _: ChunkCoord, _: PlacedChunk<Thing, BasicMaterial>) -> bool {
            false
        }
    }
    assert_eq!(Bare(Table::new()).turned(0), None);
}
