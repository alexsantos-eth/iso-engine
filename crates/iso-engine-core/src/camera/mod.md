# Camera

Where the view looks, how it follows a target and which chunks it can see. The camera is plain data over the ground;
the renderer turns it into a transform with `camera_transform`.

```rust
use iso_engine_core::camera::{
    CAMERA_FOLLOW_HALF_LIFE_MS, Camera, CameraBounds, CameraLimits, follow_camera,
};
use iso_engine_core::projection::GridPoint;

let limits = CameraLimits {
    min_zoom: 0.5,
    max_zoom: 3.0,
    bounds: CameraBounds { min_x: -100.0, min_y: -100.0, max_x: 100.0, max_y: 100.0 },
};
let start = Camera { x: 0.0, y: 0.0, zoom: 1.0 };
let target = GridPoint { x: 10.0, y: 0.0 };

let camera = follow_camera(start, target, CAMERA_FOLLOW_HALF_LIFE_MS, limits, CAMERA_FOLLOW_HALF_LIFE_MS);
assert!((camera.x - 5.0).abs() < 1e-9, "one half-life covers half the way");
```

Following is measured as a half-life instead of a fraction per frame, so it feels the same at 30 and at 144 frames
per second.

## Height

`CameraFocus` says which level of the world to look at. It stays on the top someone stands on while they jump, comes
down with them when they fall, and rises smoothly onto a higher top. Follow the point its `ground` method returns:

```rust
use iso_engine_core::actors::RenderPosition;
use iso_engine_core::camera::CameraFocus;
use iso_engine_core::projection::ProjectionConfig;

let tile = ProjectionConfig {
    tile_width: 128.0,
    tile_height: 64.0,
    elevation_step: None,
    origin_x: 0.0,
    origin_y: 0.0,
};
let mut at = RenderPosition { x: 4.0, y: 6.0, elevation: 2.0, height: 0.0 };
let mut focus = CameraFocus::new(&at);

at.height = 0.8;
let climbing = false;
assert_eq!(focus.advance(&at, climbing, 16.0), 2.0, "a jump does not move it");

let target = focus.ground(&at, tile);
```

Pass `true` during climbs and flights, and it goes up with the feet.

## Configuration

- `FocusConfig` has the times of `CameraFocus`. Give yours to `CameraFocus::with_config`.
- `follow_camera` takes its half-life as an argument; `CAMERA_FOLLOW_HALF_LIFE_MS` is the default.
- `ChunkViewConfig` says how tall and how deep a world may be when chunks are culled. Raise `rise` for a game with
  towers, or their tops disappear when their chunk leaves the view. Use it with `visible_chunks_with`.
  Its `grid` is the size of your chunks.
