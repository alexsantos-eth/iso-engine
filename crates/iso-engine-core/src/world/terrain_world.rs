use std::collections::{HashMap, HashSet};

use crate::grid::{ChunkCoord, ChunkGrid, WorldCoord};
use crate::terrain::{Material, MaterialKind, TerrainColumn, TerrainMaterial};

/// Why a column could not be edited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditError {
    /// Its chunk has not been discovered, or has no such column.
    Undiscovered(ChunkCoord),
    /// Liquid belongs below elevation zero, and everything else at zero or above.
    InvalidSurface,
}

impl std::fmt::Display for EditError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Undiscovered(ChunkCoord { cx, cy }) => {
                write!(f, "chunk ({cx}, {cy}) has not been discovered")
            }
            Self::InvalidSurface => {
                write!(f, "liquid goes below elevation zero, and only liquid does")
            }
        }
    }
}

impl std::error::Error for EditError {}

/// The terrain discovered so far, and which of its chunks are being shown.
#[derive(Clone, Debug)]
pub struct TerrainWorld<M = TerrainMaterial> {
    grid: ChunkGrid,
    discovered: HashMap<ChunkCoord, Vec<TerrainColumn<M>>>,
    visible: HashSet<ChunkCoord>,
}

impl<M: Material> TerrainWorld<M> {
    /// A world where nothing has been discovered yet.
    pub fn new(grid: ChunkGrid) -> Self {
        Self {
            grid,
            discovered: HashMap::new(),
            visible: HashSet::new(),
        }
    }

    /// The chunks it is made of.
    pub fn grid(&self) -> ChunkGrid {
        self.grid
    }

    /// Puts a chunk in and shows it, over any terrain it had; says whether it is a new one.
    pub fn load_chunk(&mut self, coord: ChunkCoord, columns: Vec<TerrainColumn<M>>) -> bool {
        let is_new = self.discovered.insert(coord, columns).is_none();
        self.visible.insert(coord);
        is_new
    }

    /// Takes a chunk out of memory and hands its terrain over.
    pub fn unload_chunk(&mut self, coord: ChunkCoord) -> Option<Vec<TerrainColumn<M>>> {
        self.visible.remove(&coord);
        self.discovered.remove(&coord)
    }

    /// Makes a chunk with `terrain` unless it is already there, without showing it; says whether it is a new one.
    pub fn discover_chunk(
        &mut self,
        coord: ChunkCoord,
        terrain: impl FnOnce() -> Vec<TerrainColumn<M>>,
    ) -> bool {
        if self.is_discovered(coord) {
            return false;
        }
        self.discovered.insert(coord, terrain());
        true
    }

    /// Shows a discovered chunk; says whether it was there.
    pub fn show_chunk(&mut self, coord: ChunkCoord) -> bool {
        let is_there = self.is_discovered(coord);
        if is_there {
            self.visible.insert(coord);
        }
        is_there
    }

    /// Stops showing a chunk, which stays in memory.
    pub fn hide_chunk(&mut self, coord: ChunkCoord) {
        self.visible.remove(&coord);
    }

    /// The columns of a discovered chunk.
    pub fn chunk(&self, coord: ChunkCoord) -> Option<&[TerrainColumn<M>]> {
        self.discovered.get(&coord).map(Vec::as_slice)
    }

    /// One column of a discovered chunk.
    pub fn column_at(&self, coord: WorldCoord) -> Option<&TerrainColumn<M>> {
        self.chunk(self.grid.chunk_of(coord))?
            .get(self.grid.index_of(coord))
    }

    /// Whether a chunk has been discovered.
    pub fn is_discovered(&self, coord: ChunkCoord) -> bool {
        self.discovered.contains_key(&coord)
    }

    /// Whether a chunk is being shown.
    pub fn is_visible(&self, coord: ChunkCoord) -> bool {
        self.visible.contains(&coord)
    }

    /// Changes a discovered column; whether it can be walked follows from its surface.
    pub fn edit_column(
        &mut self,
        coord: WorldCoord,
        elevation: i32,
        surface: M,
    ) -> Result<(), EditError> {
        if (surface.kind() == MaterialKind::Liquid) != (elevation < 0) {
            return Err(EditError::InvalidSurface);
        }
        let chunk = self.grid.chunk_of(coord);
        let column = self
            .discovered
            .get_mut(&chunk)
            .and_then(|columns| columns.get_mut(self.grid.index_of(coord)))
            .ok_or(EditError::Undiscovered(chunk))?;
        *column = TerrainColumn::new(coord, elevation, surface);
        Ok(())
    }

    /// Changes all the columns of a discovered chunk; says whether it was there.
    pub fn replace_columns(&mut self, coord: ChunkCoord, columns: Vec<TerrainColumn<M>>) -> bool {
        let Some(chunk) = self.discovered.get_mut(&coord) else {
            return false;
        };
        *chunk = columns;
        true
    }

    /// Chunks in memory, shown or not.
    pub fn discovered_count(&self) -> usize {
        self.discovered.len()
    }

    /// Chunks being shown.
    pub fn visible_count(&self) -> usize {
        self.visible.len()
    }

    /// The chunks being shown, in a stable order.
    pub fn visible_chunks(&self) -> Vec<ChunkCoord> {
        sorted(self.visible.iter().copied())
    }

    /// The discovered chunks, in a stable order.
    pub fn discovered_chunks(&self) -> Vec<ChunkCoord> {
        sorted(self.discovered.keys().copied())
    }

    /// The discovered chunks in no particular order, for callers that only scan them.
    pub fn discovered_chunks_unordered(&self) -> impl Iterator<Item = ChunkCoord> + '_ {
        self.discovered.keys().copied()
    }
}

/// `chunks` by `cx`, then by `cy`.
fn sorted(chunks: impl Iterator<Item = ChunkCoord>) -> Vec<ChunkCoord> {
    let mut chunks: Vec<_> = chunks.collect();
    chunks.sort_by_key(|coord| (coord.cx, coord.cy));
    chunks
}

#[cfg(test)]
#[path = "terrain_world.test.rs"]
mod tests;
