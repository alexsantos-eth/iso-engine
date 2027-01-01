# Water

Reflections cut to the water they fall on, and the distance from any point of the water to the shore.

```rust
use iso_engine_core::water::{SHORE_REACH, ShoreField};

let shore = ShoreField::new((0, 0), (12, 4), |x, _| x > 0);

assert!(shore.corner(1, 2) < shore.corner(4, 2), "it grows away from land");
assert_eq!(shore.corner(12, 2), SHORE_REACH, "and stops at the reach");
```

- `mirror_sprite` flips artwork about the waterline. `lay_on_water` places artwork that was already drawn from below.
- `reflection_cells` lists the cells a reflection may touch, and `reflection_piece` cuts it to each, so that it never
  shows on land.
- `blur_taps` smears a reflection more the deeper it hangs.
- `Wake` follows a body that moves through the water, such as a swimmer or a boat, and gives the points of the trail it leaves, for a shader to draw.
- `ShoreField` drives foam and shallow colours. It is measured in cells.
- `WaterCell` is the water on one cell: its level, what it sorts by and how far its corners are from the shore.

## Configuration

- `ReflectionConfig` sets how far reflections are followed and how much the water smears them. The free functions use
  `ReflectionConfig::DEFAULT`; call the methods of your own value to change them.
- `ShoreConfig` sets the reach of the shore and the cost of its steps. Use it with `ShoreField::with_config`.
- `WakeConfig` sets how long a wake lasts and where it starts. Use it with `Wake::with_config`.

`BLUR_TAPS` and `WAKE_POINTS` are compile-time values, because they are the lengths of arrays.
