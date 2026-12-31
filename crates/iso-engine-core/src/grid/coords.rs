use std::fmt;

/// Cells along each side of a chunk.
pub const CHUNK_SIZE: i32 = 32;
/// Largest absolute value a coordinate may have, so that a key fits in 64 bits.
pub const MAX_GRID_COORD: i32 = (1 << 20) - 1;
const SPAN: u64 = (2 * MAX_GRID_COORD + 1) as u64;

/// A column of the world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct WorldCoord {
    /// Position towards the upper right of the screen.
    pub x: i32,
    /// Position towards the upper left of the screen.
    pub y: i32,
}

/// A square of [`CHUNK_SIZE`] by [`CHUNK_SIZE`] columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChunkCoord {
    /// Position in chunks along world `x`.
    pub cx: i32,
    /// Position in chunks along world `y`.
    pub cy: i32,
}

/// A column within its chunk, `0..CHUNK_SIZE` on both axes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LocalCoord {
    /// Position along world `x`.
    pub lx: i32,
    /// Position along world `y`.
    pub ly: i32,
}

/// A rectangle of columns, corners included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldRect {
    /// Lowest world `x`.
    pub min_x: i32,
    /// Lowest world `y`.
    pub min_y: i32,
    /// Highest world `x`.
    pub max_x: i32,
    /// Highest world `y`.
    pub max_y: i32,
}

/// A [`WorldCoord`] packed in one number, for maps and sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CellKey(u64);

impl CellKey {
    /// The packed number.
    pub const fn as_u64(self) -> u64 {
        self.0
    }
}

/// A [`ChunkCoord`] packed in one number, for maps and sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChunkKey(u64);

impl ChunkKey {
    /// The packed number.
    pub const fn as_u64(self) -> u64 {
        self.0
    }
}

/// A coordinate beyond [`MAX_GRID_COORD`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridCoordOutOfRange {
    /// The offending `x`.
    pub x: i32,
    /// The offending `y`.
    pub y: i32,
}

impl fmt::Display for GridCoordOutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Grid coordinate out of range: ({}, {})", self.x, self.y)
    }
}

impl std::error::Error for GridCoordOutOfRange {}

/// Checks that `coord` is within [`MAX_GRID_COORD`] on both axes.
pub fn assert_grid_coord(coord: WorldCoord) -> Result<(), GridCoordOutOfRange> {
    let range = -MAX_GRID_COORD..=MAX_GRID_COORD;
    if range.contains(&coord.x) && range.contains(&coord.y) {
        Ok(())
    } else {
        Err(GridCoordOutOfRange {
            x: coord.x,
            y: coord.y,
        })
    }
}

fn pack_key(coord: WorldCoord) -> Result<u64, GridCoordOutOfRange> {
    assert_grid_coord(coord)?;
    let x = (coord.x + MAX_GRID_COORD) as u64;
    let y = (coord.y + MAX_GRID_COORD) as u64;
    Ok(x * SPAN + y)
}

fn unpack_key(key: u64) -> WorldCoord {
    WorldCoord {
        x: (key / SPAN) as i32 - MAX_GRID_COORD,
        y: (key % SPAN) as i32 - MAX_GRID_COORD,
    }
}

/// Packs `coord` into its key.
pub fn cell_key(coord: WorldCoord) -> Result<CellKey, GridCoordOutOfRange> {
    pack_key(coord).map(CellKey)
}

/// The coordinate packed in `key`.
pub fn cell_from_key(key: CellKey) -> WorldCoord {
    unpack_key(key.0)
}

/// Packs `coord` into its key.
pub fn chunk_key(coord: ChunkCoord) -> Result<ChunkKey, GridCoordOutOfRange> {
    pack_key(WorldCoord {
        x: coord.cx,
        y: coord.cy,
    })
    .map(ChunkKey)
}

/// The chunk packed in `key`.
pub fn chunk_from_key(key: ChunkKey) -> ChunkCoord {
    let coord = unpack_key(key.0);
    ChunkCoord {
        cx: coord.x,
        cy: coord.y,
    }
}

/// The chunk that holds `coord`, for negative coordinates too.
pub fn to_chunk_coord(coord: WorldCoord) -> ChunkCoord {
    ChunkCoord {
        cx: coord.x.div_euclid(CHUNK_SIZE),
        cy: coord.y.div_euclid(CHUNK_SIZE),
    }
}

/// Where `coord` is within its chunk.
pub fn to_local_coord(coord: WorldCoord) -> LocalCoord {
    LocalCoord {
        lx: coord.x.rem_euclid(CHUNK_SIZE),
        ly: coord.y.rem_euclid(CHUNK_SIZE),
    }
}

/// The column at `local` of `chunk`.
pub fn to_world_coord(chunk: ChunkCoord, local: LocalCoord) -> WorldCoord {
    WorldCoord {
        x: chunk.cx * CHUNK_SIZE + local.lx,
        y: chunk.cy * CHUNK_SIZE + local.ly,
    }
}

/// The columns `chunk` covers.
pub fn chunk_rect(chunk: ChunkCoord) -> WorldRect {
    WorldRect {
        min_x: chunk.cx * CHUNK_SIZE,
        min_y: chunk.cy * CHUNK_SIZE,
        max_x: (chunk.cx + 1) * CHUNK_SIZE - 1,
        max_y: (chunk.cy + 1) * CHUNK_SIZE - 1,
    }
}

/// The square of chunks within `radius` of `centre`, row by row.
pub fn chunks_around(centre: ChunkCoord, radius: i32) -> Vec<ChunkCoord> {
    let mut chunks = Vec::new();
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            chunks.push(ChunkCoord {
                cx: centre.cx + dx,
                cy: centre.cy + dy,
            });
        }
    }
    chunks
}

/// The chunks that touch `rect`, row by row; none for an inverted rectangle.
pub fn chunks_in_rect(rect: WorldRect) -> Vec<ChunkCoord> {
    if rect.max_x < rect.min_x || rect.max_y < rect.min_y {
        return Vec::new();
    }
    let min = to_chunk_coord(WorldCoord {
        x: rect.min_x,
        y: rect.min_y,
    });
    let max = to_chunk_coord(WorldCoord {
        x: rect.max_x,
        y: rect.max_y,
    });
    let mut chunks = Vec::new();
    for cy in min.cy..=max.cy {
        for cx in min.cx..=max.cx {
            chunks.push(ChunkCoord { cx, cy });
        }
    }
    chunks
}

#[cfg(test)]
#[path = "coords.test.rs"]
mod tests;
