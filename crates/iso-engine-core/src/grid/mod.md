# Grid

Typed coordinates and spatial containers for a world of cells grouped in chunks. Everything else in the engine
speaks in these types, so a bare pair of integers never has to be guessed at.

| Type | Meaning |
| --- | --- |
| `WorldCoord` | An absolute column of the world, `x` to the upper right of the screen and `y` to the upper left. |
| `ChunkCoord` | A square of columns, 32 a side unless the game says otherwise. |
| `LocalCoord` | A column inside its chunk. |
| `WorldRect` | A rectangle of columns, corners included. |

Conversions use Euclidean division, so negative coordinates land in the right chunk: column `-1` is local `31`
of chunk `-1`.

```rust
use iso_engine_core::grid::{CellMap, ChunkCoord, WorldCoord, to_chunk_coord, to_local_coord};

let column = WorldCoord { x: -1, y: 40 };
assert_eq!(to_chunk_coord(column), ChunkCoord { cx: -1, cy: 1 });
assert_eq!(to_local_coord(column).lx, 31);

let mut chests = CellMap::new();
chests.insert(column, "gold")?;
assert_eq!(chests.get(column)?, Some(&"gold"));
# Ok::<(), iso_engine_core::grid::GridCoordOutOfRange>(())
```

## Chunks of another size

`to_chunk_coord`, `chunk_rect` and the other free functions use chunks of `CHUNK_SIZE` columns a side. A `ChunkGrid` has
the same conversions for any size:

```rust
use iso_engine_core::grid::{ChunkCoord, ChunkGrid, WorldCoord};

let grid = ChunkGrid::new(16)?;
assert_eq!(grid.chunk_of(WorldCoord { x: 20, y: -1 }), ChunkCoord { cx: 1, cy: -1 });
# Ok::<(), iso_engine_core::grid::InvalidChunkSize>(())
```

## Containers

- `CellMap` holds one value per cell and iterates in a stable order.
- `SpatialIndex` holds items that stand on several cells, and answers rectangle and radius queries in insertion
  order, whatever the hasher does. A failed insert or move leaves the index as it was.
- `PoissonScatter` spreads points with a minimum distance between them. It is a pure function of the seed, so
  neighbouring chunks agree on their shared edge no matter which is generated first.

## Contracts

- `MAX_GRID_COORD` is a compile-time value, because keys depend on it.
- The columns of a chunk are always kept in the order of `ChunkGrid::columns`: along `y` first.
- Coordinates beyond `MAX_GRID_COORD` are errors, never silently wrapped.
