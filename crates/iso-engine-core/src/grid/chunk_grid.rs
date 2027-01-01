use super::coords::{CHUNK_SIZE, ChunkCoord, LocalCoord, WorldCoord, WorldRect};

/// How the columns of a world are grouped in chunks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ChunkGrid {
    size: i32,
}

/// A chunk of no columns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidChunkSize(pub i32);

impl std::fmt::Display for InvalidChunkSize {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "a chunk needs at least one column a side, not {}",
            self.0
        )
    }
}

impl std::error::Error for InvalidChunkSize {}

impl ChunkGrid {
    /// The engine's own chunks, of [`CHUNK_SIZE`] columns a side.
    pub const DEFAULT: Self = Self { size: CHUNK_SIZE };

    /// Chunks of `size` columns a side, at least one.
    pub const fn new(size: i32) -> Result<Self, InvalidChunkSize> {
        if size < 1 {
            return Err(InvalidChunkSize(size));
        }
        Ok(Self { size })
    }

    /// Columns along each side of a chunk.
    pub const fn size(self) -> i32 {
        self.size
    }

    /// Columns in a chunk.
    pub const fn area(self) -> usize {
        self.size as usize * self.size as usize
    }

    /// The chunk that holds `coord`, for negative coordinates too.
    pub const fn chunk_of(self, coord: WorldCoord) -> ChunkCoord {
        ChunkCoord {
            cx: coord.x.div_euclid(self.size),
            cy: coord.y.div_euclid(self.size),
        }
    }

    /// Where `coord` is within its chunk.
    pub const fn local_of(self, coord: WorldCoord) -> LocalCoord {
        LocalCoord {
            lx: coord.x.rem_euclid(self.size),
            ly: coord.y.rem_euclid(self.size),
        }
    }

    /// The column at `local` of `chunk`.
    pub const fn world_of(self, chunk: ChunkCoord, local: LocalCoord) -> WorldCoord {
        WorldCoord {
            x: chunk.cx * self.size + local.lx,
            y: chunk.cy * self.size + local.ly,
        }
    }

    /// Place of `coord` in the columns of its chunk, which go along `y` first.
    pub const fn index_of(self, coord: WorldCoord) -> usize {
        let local = self.local_of(coord);
        (local.lx * self.size + local.ly) as usize
    }

    /// The columns `chunk` covers.
    pub const fn rect(self, chunk: ChunkCoord) -> WorldRect {
        WorldRect {
            min_x: chunk.cx * self.size,
            min_y: chunk.cy * self.size,
            max_x: (chunk.cx + 1) * self.size - 1,
            max_y: (chunk.cy + 1) * self.size - 1,
        }
    }

    /// The coordinates of the columns of `chunk`, in the order they are kept in.
    pub fn columns(self, chunk: ChunkCoord) -> impl Iterator<Item = WorldCoord> {
        let rect = self.rect(chunk);
        (rect.min_x..=rect.max_x)
            .flat_map(move |x| (rect.min_y..=rect.max_y).map(move |y| WorldCoord { x, y }))
    }

    /// The chunks that touch `rect`, row by row; none for an inverted rectangle.
    pub fn chunks_in(self, rect: WorldRect) -> Vec<ChunkCoord> {
        if rect.max_x < rect.min_x || rect.max_y < rect.min_y {
            return Vec::new();
        }
        let min = self.chunk_of(WorldCoord {
            x: rect.min_x,
            y: rect.min_y,
        });
        let max = self.chunk_of(WorldCoord {
            x: rect.max_x,
            y: rect.max_y,
        });
        (min.cy..=max.cy)
            .flat_map(|cy| (min.cx..=max.cx).map(move |cx| ChunkCoord { cx, cy }))
            .collect()
    }
}

impl Default for ChunkGrid {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "chunk_grid.test.rs"]
mod tests;
