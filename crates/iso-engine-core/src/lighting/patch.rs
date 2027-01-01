use crate::grid::{ChunkCoord, ChunkGrid, WorldRect};
use crate::lighting::{MapArea, SHADOW_MAP_MARGIN, ShadowMap};

/// The part of one chunk's map a patch bakes again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapPatch {
    /// The chunk whose map is patched.
    pub coord: ChunkCoord,
    /// The columns copied over the chunk's map: the stale ones inside it.
    pub inner: MapArea,
    /// The columns baked: `inner` and a tile around it.
    pub baked: MapArea,
}

/// Texels to copy over a chunk's map: `width` × `height` of them, row by row, landing at `(x, y)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PatchCopy {
    /// Left texel in the chunk's map.
    pub x: u32,
    /// Top texel in the chunk's map.
    pub y: u32,
    /// Texels across.
    pub width: u32,
    /// Texels down.
    pub height: u32,
    /// Coverage of the copied texels, row by row.
    pub alpha: Vec<u8>,
}

/// The map a chunk's bake covers: its columns and the margin around them.
pub fn chunk_map_area(coord: ChunkCoord) -> MapArea {
    chunk_map_area_with(ChunkGrid::DEFAULT, coord, SHADOW_MAP_MARGIN)
}

/// [`chunk_map_area`] with `margin` tiles around a chunk of `grid`.
pub fn chunk_map_area_with(grid: ChunkGrid, coord: ChunkCoord, margin: i32) -> MapArea {
    let WorldRect {
        min_x,
        min_y,
        max_x,
        max_y,
    } = grid.rect(coord);
    MapArea {
        min_x,
        min_y,
        max_x,
        max_y,
    }
    .grown(margin)
}

/// The patch `coord`'s map needs for the stale columns `stale`, or `None` when they miss it.
pub fn patch_of(coord: ChunkCoord, stale: WorldRect) -> Option<MapPatch> {
    patch_of_with(ChunkGrid::DEFAULT, coord, stale, SHADOW_MAP_MARGIN)
}

/// [`patch_of`] for maps baked with `margin` tiles around a chunk of `grid`.
pub fn patch_of_with(
    grid: ChunkGrid,
    coord: ChunkCoord,
    stale: WorldRect,
    margin: i32,
) -> Option<MapPatch> {
    let map = chunk_map_area_with(grid, coord, margin);
    let stale = MapArea {
        min_x: stale.min_x,
        min_y: stale.min_y,
        max_x: stale.max_x,
        max_y: stale.max_y,
    };
    let inner = stale.meet(map)?;
    let baked = inner.grown(margin).meet(map)?;
    Some(MapPatch {
        coord,
        inner,
        baked,
    })
}

/// The texels of `inner` out of `map` (baked over a larger area), and where they land.
pub fn copy_patch(map: &ShadowMap, inner: MapArea, chunk_map: MapArea) -> PatchCopy {
    let per_tile = map.pixels_per_tile;
    let width = inner.columns().max(0) as u32 * per_tile;
    let height = inner.rows().max(0) as u32 * per_tile;
    let from_x = (inner.min_x - map.area.min_x) as u32 * per_tile;
    let from_y = (inner.min_y - map.area.min_y) as u32 * per_tile;
    let mut alpha = Vec::with_capacity((width * height) as usize);
    for row in from_y..from_y + height {
        let start = (row * map.width + from_x) as usize;
        alpha.extend_from_slice(&map.alpha[start..start + width as usize]);
    }
    PatchCopy {
        x: (inner.min_x - chunk_map.min_x) as u32 * per_tile,
        y: (inner.min_y - chunk_map.min_y) as u32 * per_tile,
        width,
        height,
        alpha,
    }
}

#[cfg(test)]
#[path = "patch.test.rs"]
mod tests;
