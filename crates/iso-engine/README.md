# iso-engine

An isometric game engine for Rust, built on [Macroquad](https://macroquad.rs). Depend on this crate to make a game: it
re-exports `iso-engine-core`, which holds the logic, together with the Macroquad version it was built with.

```rust
use iso_engine::prelude::*;

let view = ProjectionConfig {
    tile_width: 64.0,
    tile_height: 32.0,
    elevation_step: None,
    origin_x: 0.0,
    origin_y: 0.0,
};
let screen = project_grid_point(GridPoint { x: 1.0, y: 0.0 }, view);
assert_eq!((screen.x, screen.y), (32.0, -16.0));
```

The renderer is being moved here from the game the engine was born in; the
[roadmap](https://github.com/alexsantos-eth/iso-engine/blob/main/docs/ROADMAP.md) says what has landed.
