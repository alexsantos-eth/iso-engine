# Paths

Deterministic pathfinding over the grid, and roads that lay themselves over terrain.

```rust
use iso_engine_core::grid::{WorldCoord, WorldRect};
use iso_engine_core::paths::find_path;

let area = WorldRect { min_x: 0, min_y: 0, max_x: 4, max_y: 4 };
let goal = WorldCoord { x: 4, y: 0 };
let wall = |cell: WorldCoord| cell.x == 2 && cell.y < 4;

let path = find_path(
    area,
    &[WorldCoord { x: 0, y: 0 }],
    |cell| cell == goal,
    |_, to| if wall(to) { f64::INFINITY } else { 1.0 },
    |cell| f64::from((goal.x - cell.x).abs() + (goal.y - cell.y).abs()),
)
.expect("there is a way round");

assert_eq!(path.len(), 13);
assert!(path.iter().all(|&cell| !wall(cell)));
```

- `find_path` is A\* over side neighbours. An infinite cost is a wall. Ties are broken by insertion order, so the same
  input always gives the same path.
- `connect_roads` joins a set of `RoadConnector`s into one network over terrain columns, avoiding water, occupied
  cells and steps taller than a block.
- `pave` turns marked columns into road, and `place_stairs` puts a flight of steps wherever a road climbs one block.

`connect_roads_with`, `pave_with` and `place_stairs_with` lay roads made of the game's own
[materials](crate::terrain::Material).

Roads are never laid on their own: a game that does not call these functions has none. For villages with streets, and roads from
each to the next, see [`settlements`](crate::settlements).
