# Wind

One wind for everything it moves: what sways where it stands, and what it carries.

```rust
use iso_engine_core::assets::SwayParams;
use iso_engine_core::wind::{WindConfig, sway_phase};

let wind = WindConfig::DEFAULT;
let crown = SwayParams { cut: 0.6, amplitude: 2.0, period: 3_000.0 };

// Each one starts at a different point, so that a forest does not move as one.
let lean = wind.sway(&crown, sway_phase("pine@4,9"), 1_234.0, wind.strength);
assert!(lean.abs() <= 2.0 * wind.strength);

// What floats is carried along, harder in a gust.
let (east, south) = wind.push_at(1_234.0, wind.strength);
assert!(east > 0.0 && south > 0.0);
```

Time is in milliseconds, and it is the time of the screen, not of the world: wind is something you see, and it changes
nothing in the simulation.

## Parts

- `WindConfig::sway` says how far the top of a sprite leans, in pixels. Cut the sprite with
  [`sway_cut`](crate::assets::sway_cut): the part under the cut stays still and the one above leans.
- `sway_phase` gives each thing its own start, from its id.
- `WindConfig::push_at` is the force of the wind along x and y. Multiply it by how light a thing is.
- `strength` is an argument, so that it can change with the place: each biome can have its own.

## Configuration

`WindConfig` has the direction, the strength and the gusts.
