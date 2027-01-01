# Projection

The isometric transform between the ground and the screen. It is the only place with projection formulas: drawing,
picking, culling and draw order all go through it, so they cannot disagree.

World `x` runs to the upper right and world `y` to the upper left, so a larger `x + y` is farther from the camera.
Screen `y` grows downwards.

```rust
use iso_engine_core::projection::{GridPoint, ProjectionConfig, project_block};

let view = ProjectionConfig {
    tile_width: 64.0,
    tile_height: 32.0,
    elevation_step: Some(20.0),
    origin_x: 400.0,
    origin_y: 300.0,
};
let block = project_block(GridPoint { x: 2.0, y: 0.0 }, 1.0, view);

assert_eq!((block.screen_x, block.base_screen_y), (464.0, 268.0));
assert_eq!(block.screen_y, 248.0, "one block up is 20 pixels higher");
```

`base_screen_y` ignores elevation on purpose: draw order is decided by where something stands on the ground, not by
how high it is drawn.

`voxel_faces` gives the three visible faces of a small block around the origin, for particles.

`ProjectionConfig` knows nothing about the window. The camera applies zoom and centring on top of it.
