# Terrain

A landscape of columns drawn from a seed: heights, surfaces, and the masks that make neighbouring blocks join.

```rust
use iso_engine_core::grid::{ChunkCoord, WorldCoord};
use iso_engine_core::terrain::{TerrainConfig, TerrainGenerator};

let hills = TerrainConfig {
    seed: 42,
    max_elevation: 8,
    height_scale: 80.0,
    ..TerrainConfig::default()
};
let generator = TerrainGenerator::new(hills).expect("a valid landscape");

let chunk = generator.generate_chunk(ChunkCoord { cx: 0, cy: 0 });
assert_eq!(chunk[0], generator.column_at(WorldCoord { x: 0, y: 0 }));
```

Noise is sampled at absolute coordinates, so a chunk is the same whichever order the world is explored in, and chunks
meet without seams.

## Parts

- `TerrainColumn` is the top of a column; `blocks_from` expands it into the blocks below.
- `connection_mask`, `narrow_road_mask` and `corner_mask` turn a neighbourhood into the index of a tile set. Side
  masks use bit `1` for `+x`, `2` for `+y`, `4` for `-x` and `8` for `-y`.
- `stairs_direction` says which way a road climbs at a column.
- `NoiseField`, `TintZones` and `VariantPicker` decorate surfaces with patches that are stable for a seed.
- `derive_seed` gives every system its own stream from the world's seed, so adding one does not disturb the others.

## Configuration

- `TerrainConfig` shapes the landscape: seed, elevation range, noise scales, bare-ground patches and water level.
  Invalid values are rejected when the generator is built.
- `VariantConfig` sets how surface variants clump together. Use it with `VariantPicker::with_config`.

`TerrainMaterial` is still a closed list. Letting a game declare its own materials is on the
[roadmap](https://github.com/alexsantos-eth/iso-engine/blob/main/docs/ROADMAP.md).
