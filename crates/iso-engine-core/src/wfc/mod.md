# Wave function collapse

Fills a chunk with things that respect each other. Each cell starts as anything that fits there. The solver decides the
cells with the fewest options first, and each thing that grows takes options away from its neighbours.

```rust
use iso_engine_core::footprint::{Footprint, FootprintAxis};
use iso_engine_core::grid::WorldCoord;
use iso_engine_core::terrain::{TerrainColumn, TerrainMaterial};
use iso_engine_core::wfc::{SimpleBlueprint, WfcConfig, WfcInput, WfcRules, solve_chunk};

let meadow: Vec<TerrainColumn> = (0..16 * 16)
    .map(|index| TerrainColumn {
        coord: WorldCoord { x: index / 16, y: index % 16 },
        elevation: 0,
        surface: TerrainMaterial::Grass,
        walkable: true,
    })
    .collect();

let grows_on_grass = |id: &str, length| SimpleBlueprint {
    id: id.to_owned(),
    footprint: Footprint::new(length, 1, FootprintAxis::X),
    surfaces: vec![TerrainMaterial::Grass],
};
let blueprints = [grows_on_grass("log", 2), grows_on_grass("bush", 1)];

// Nothing grows on most cells. Bushes are three times as common as logs, and there are never more than four logs.
let mut rules = WfcRules::new(20.0, [("log", 1.0), ("bush", 3.0)]);
rules.max_per_chunk.insert("log".to_owned(), 4.0);

let grown = solve_chunk(WfcInput {
    columns: &meadow,
    blueprints: &blueprints,
    rules: &rules,
    seed: 7,
    config: WfcConfig::DEFAULT,
});
assert!(!grown.is_empty());
assert!(grown.iter().filter(|thing| thing.blueprint == 0).count() <= 4);
```

## Rules

- `weights` says how common each blueprint is, and `empty_weight` how common it is that nothing grows. A weight of `0`
  keeps a blueprint out.
- `max_per_chunk` caps a blueprint, or a whole group of them named in `families`.
- `clusters` gathers blueprints in clumps: meadows here, rocks there.

`WfcRules::parse` reads them from JSON (`schemaVersion`, `emptyWeight`, `weights`, `families`, `maxPerChunk`,
`clusters`) and says what is wrong with them. Rules built in code are used as they are.

## Your own things

Implement `Blueprint` for the type your game already has. `stands_on` answers for each cell, so a pier can have one end
on the sand and the other in the water.

## In a world

`solve_chunk` does everything at once. To spread the work over frames, make a `WfcSolve` and call `advance` once in
each. Before that, tell it about the place:

- `with_occupied`: columns where something already stands.
- `with_excluded`: blueprints that something else places, such as the trees of a biome.
- `with_multipliers`: how the weights change from column to column, such as inside a village.

Solve chunks one by one: each depends only on the seed, its columns and what was there before, so the order in which a
player finds them does not matter. Nothing grows across the edge of a chunk.
