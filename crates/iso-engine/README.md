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

On top of the logic, this crate has:

| Module | What it gives you |
| --- | --- |
| `game` | The loop: say the rules of your game, and the engine plays and draws it |
| `sprites` | The atlas, and the queue that draws everything in order |
| `blocks` | The ground: roads that join, stairs, edges that blend and water |
| `scene` | The shader of the world: light on normal maps, shadows, water and clouds |
| `reflections` | What the water shows of what stands over it |
| `particles` | Sparks, flames, smoke and what shines on its own |
| `shadows` | The shadows of everything that stands or moves, by the sun and by fires |
| `presentation` | The colour of each phase, depth of field, haze, lens and your own screen effects |
| `lights` | Lamps, windows and the light they throw |
| `guide` | A cursor and keys that show what to do, with notes and marks |
| `maker` | A map editor inside your game, with the mouse and the keyboard |
| `minimap` | The world around the player on a small round map, and a compass |
| `input` | Keys the player can change, fingers and the mouse |
| `audio` | Sounds that play once, that repeat and that come from the world |
| `loading` | A bar that keeps moving, lines to read meanwhile and files fetched together |
| `device` | Saves and settings, languages and whether it is for fingers |
| `testbed` | Your game played from a file, with pictures and a report |
| `gpu` | Loading shaders, and testing what they draw |

Start with `game`; use the other modules on their own when you need to do something your way. The
[changelog](https://github.com/alexsantos-eth/iso-engine/blob/main/CHANGELOG.md) says what each version brings.
