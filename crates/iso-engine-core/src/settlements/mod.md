# Settlements

Villages with their blocks, streets and lots, and the roads from each to the next. A world has none until the game asks for
them: this module says where they are, and the game paves the streets and raises the buildings.

```rust
use iso_engine_core::grid::{ChunkCoord, ChunkGrid};
use iso_engine_core::settlements::{Picks, SettlementConfig, WorldSettlements, ZoneRole};
use iso_engine_core::terrain::{BasicMaterial, RoadSurfaces, TerrainConfig, TerrainGenerator};

# fn main() -> Result<(), Box<dyn std::error::Error>> {
let config = TerrainConfig::default();
let land = TerrainGenerator::new(config).expect("the defaults are valid");

// How high a column is, or `None` where nobody would build.
let ground = land.clone();
let villages = WorldSettlements::new(config.seed, SettlementConfig::default())?.on_land(move |at| {
    let column = ground.column_at(at);
    (column.surface == BasicMaterial::Cover).then_some(column.elevation)
});

// When a chunk is filled.
let chunk = ChunkCoord { cx: 0, cy: 0 };
let mut columns = land.generate_chunk(chunk);
villages.pave(RoadSurfaces::DEFAULT, &mut columns);
for lot in villages.lots_in(ChunkGrid::DEFAULT.rect(chunk)) {
    let buildings: &[(usize, f64)] = match villages.config().zones[lot.zone].role {
        ZoneRole::Center => &[(0, 1.0)],
        ZoneRole::Park => &[(1, 1.0)],
        _ => &[(2, 3.0), (3, 1.0)],
    };
    for building in Picks::new(config.seed, lot.anchor, buildings.iter().copied()) {
        // Raise it at the back of the lot and go on to the next lot, or try another one if it does not fit there.
        let _at = lot.back((2, 1));
        # let _ = building;
        # break;
    }
}
# Ok(())
# }
```

`cargo run --example villages` is a country made like this.

## How they are laid

- The world is cut into square sites of `spacing` columns, and each has one settlement at most. Everything comes from the
  seed and the coordinates, so there is nothing to save, chunks always match and they can be made in any order.
- A settlement is a grid of blocks. The one in the middle has a street around it, and a road goes from there to each side and
  out. Some blocks lose a corner or a side, join a neighbour or are cut by an alley (`ShapeShares`).
- Each block is of a `Zone`, which plays a `ZoneRole`. Several zones can be `Residential` or `Park`, and each gets blocks by its
  `share`. The game knows a zone by its place in the list, and decides what goes on its lots.
- The blocks nearest to the viewer are often parks (`front_park`), and a `Verge` is the row of a block right in front of a street.
  Put nothing high there, or it will hide who walks by.
- `on_land` takes away the blocks without land, and the settlements without land in their middle. The rest do not move.

## Buildings

`lots_in` gives the lots whose corner is in a chunk. A lot can go on into the next one, so ask the generator, not the chunk, how
high its columns are. `Picks` goes through what could stand there in an order that is always the same for that lot, and
`Lot::back` puts it away from the viewer, with its yard in front.

What no settlement can lack goes in `musts`, as the numbers your game gives to its buildings: each of them has a level lot kept
for it, in `Lot::must`. Hand it to `Picks::after`. For a `uniform` zone, pick with `lot.block` in place of `lot.anchor`, and the
whole block tries the same first.

## Roads

`pave` lays streets and roads with their stairs. To keep the roads off something, call `paving_over`, which asks you about each
column, and give its answer to [`pave_with`](crate::paths::pave_with). For settlements with no roads between them, set
`roads.joined` to `false`.

`Settlement::gates` are the ends of the roads out of it, a good place for a sign, and `start` is a good place for a new player: on a
road into the nearest settlement that has all it must.

## Configuration

`SettlementConfig`, with its `SettlementLayout`, `ShapeShares`, `RoadNetwork` and `Zone`s. `check` says what is wrong with one.
