# World

The world in memory: it makes the chunks around the player, fills them, shows them, and lets go of those left behind.

Say what your world is made of with `WorldContent`, and hand it to a `ChunkManager`. A `TerrainGenerator` is a
world of bare terrain by itself:

```rust
use iso_engine_core::grid::ChunkCoord;
use iso_engine_core::terrain::{TerrainConfig, TerrainGenerator};
use iso_engine_core::world::ChunkManager;

let generator = TerrainGenerator::new(TerrainConfig::default())?;
let mut world = ChunkManager::new(generator);

let player = ChunkCoord { cx: 0, cy: 0 };
world.set_focus(&[player]);
for _frame in 0..9 {
    world.tick();
}
assert_eq!(world.terrain().visible_chunks().len(), 9, "the player's chunk and those around it");
# Ok::<(), iso_engine_core::terrain::InvalidTerrainConfig>(())
```

Chunks come one per tick and nearest first, so the ground under the player never waits for a hill on the horizon.

## Entities

Implement `WorldEntity` for whatever stands on your world, and `WorldContent` to place it:

```rust
use iso_engine_core::grid::{ChunkCoord, ChunkGrid, WorldCoord};
use iso_engine_core::terrain::{TerrainColumn, TerrainConfig, TerrainGenerator, TerrainMaterial};
use iso_engine_core::world::{ChunkManager, PlacedAtOnce, SavedEntity, WorldContent, WorldEntity};

struct Tree(WorldCoord);

impl WorldEntity for Tree {
    fn cell(&self) -> WorldCoord {
        self.0
    }
}

struct Forest(TerrainGenerator);

impl WorldContent for Forest {
    type Material = TerrainMaterial;
    type Entity = Tree;
    type Task = PlacedAtOnce<Tree>;

    fn terrain(&self, grid: ChunkGrid, chunk: ChunkCoord) -> Vec<TerrainColumn> {
        self.0.generate_chunk_with(grid, chunk)
    }

    fn place(&self, _: ChunkCoord, columns: Vec<TerrainColumn>) -> Self::Task {
        let grass = columns.iter().filter(|column| column.surface == TerrainMaterial::Grass);
        let trees = grass.step_by(7).map(|column| Tree(column.coord)).collect();
        PlacedAtOnce::new(columns, trees)
    }

    fn save_entity(&self, tree: &Tree) -> SavedEntity {
        SavedEntity {
            instance_id: format!("tree@{},{}", tree.0.x, tree.0.y),
            blueprint_id: "tree".to_owned(),
            x: tree.0.x,
            y: tree.0.y,
            elevation: 0,
            state: serde_json::json!({}),
        }
    }

    fn restore_entity(&self, saved: &SavedEntity) -> Option<Tree> {
        (saved.blueprint_id == "tree").then_some(Tree(WorldCoord { x: saved.x, y: saved.y }))
    }
}

let mut world = ChunkManager::new(Forest(TerrainGenerator::new(TerrainConfig::default())?));
let home = ChunkCoord { cx: 0, cy: 0 };
world.set_focus(&[home]);
world.tick();
world.settle();
assert!(!world.entities(home).expect("settled").is_empty());
# Ok::<(), iso_engine_core::terrain::InvalidTerrainConfig>(())
```

`place` must depend on nothing but the chunk and the content. Then the world is the same whatever way the player walks.
It may change the columns too, for example to lay a road to a door.

## Time

Placing a full chunk may take longer than a frame. By default each one runs on a thread of its own, and its entities
appear when it ends: `entities` returns `None` until then.

The web has no threads, so give the manager a `PlacementBudget` there. Each `tick` then runs `PlacementTask::step` until
the time is up. Make a task of your own, with short steps, instead of `PlacedAtOnce`. `wfc::WfcSolve` already works
that way. Both ways give the same world.

`settle` and `settle_chunk` finish at once what has started. If a placement panics on its thread, its chunk stays bare
and is listed in `failed_chunks`.

## Memory

Chunks that leave the `keep` radius are hidden, not forgotten. To free them, ask for `next_unload_candidate` once per
frame, and put what `unload_chunk` returns in a `ChunkArchive`. When the player comes back, take it from there with
`load_from_save` before the next `tick`: a chunk that is already there is not made again.

## Saves

`ChunkArchive::snapshot` makes a `WorldSave` with the chunks and two JSON objects for the game's own needs, `player` and
`systems`. It is plain data: write it as JSON wherever the platform keeps its files. `parse_world_save` checks it
on the way back, and says what is wrong and where.

`load_from_save` returns a `LoadReport` with the blueprints your game no longer has. `seed_systems` and `saved_seed`
keep the seed of the world, and `fresh_seed` makes a new one.

Give your game its own `SaveFormat`, so that it does not open the saves of another.

## Configuration

`StreamConfig` sets the size of the chunks, how far they reach and how many change per tick:

```rust
use iso_engine_core::grid::ChunkGrid;
use iso_engine_core::world::{ChunkRadii, StreamConfig};

const STREAM: StreamConfig = StreamConfig {
    radii: ChunkRadii { load: 3, prefetch: 4, keep: 6 },
    discovered_per_tick: 4,
    ..StreamConfig::DEFAULT
};
let small_chunks = StreamConfig { grid: ChunkGrid::new(16)?, ..STREAM };
# Ok::<(), iso_engine_core::grid::InvalidChunkSize>(())
```

Use the same `ChunkGrid` in `SaveFormat` and in `camera::ChunkViewConfig`. Saves made with another size are refused.
