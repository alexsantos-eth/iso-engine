# Touch

Playing with the fingers, with a stick that has no place of its own: it appears under the first thumb that lands.
This module only needs to know where the fingers are, so it can be tested without a screen. In a game,
`iso_engine::input::read_touches` gives them and `StickStyle` draws the stick.

```rust
use iso_engine_core::touch::{Touch, TouchControls, TouchPhase};

let finger = |phase, x, y| Touch { id: 1, phase, x, y };
let mut controls = TouchControls::new(true);

controls.update(960.0, 600.0, &[finger(TouchPhase::Started, 700.0, 400.0)], 0.0);
let frame = controls.update(960.0, 600.0, &[finger(TouchPhase::Moved, 760.0, 400.0)], 16.0);

assert!(frame.run, "pushed to its edge, it runs");
assert!(frame.walk.x > 0.0 && frame.walk.y < 0.0, "right on the screen is a diagonal of the ground");
```

## What the fingers ask for

Each `update` returns a `TouchFrame`:

| The player | It says |
| --- | --- |
| Pushes the stick | `walk`, on the ground, and `magnitude`. It is analogue: half a push is half the speed |
| Pushes it to its edge | `run`. A thumb that comes back a little keeps running |
| Touches anywhere else meanwhile | `tapped` in that frame and `tap_held` until the finger leaves: a jump, for example |
| Leaves the finger still on it | `resting`: an action that is held, for example |

Two fingers on a stick that is not pushed hold the view instead. `camera_gesture` tells how far they drag and how much
they pinch; give it to `iso_engine::input::PointerLook`.

The interface goes first: say with `set_blocks` which areas of the screen belong to it, and the fingers that land there
are left alone. Call it every frame if your buttons come and go.

`visible` starts as you say and turns on with the first touch, so a game can show the controls of a phone only on one.

`add_walks` joins the walk of the stick with the keyboard's, without going faster than either.

## Configuration

`TouchControls::with_config` takes a `TouchConfig`: how long a finger has to be still to be `resting`, a
`StickLayoutConfig` with the sizes, and a `StickConfig` with the push. Set its `walk_speed` and `run_speed` to those of your
`WalkerConfig`, so that the speed grows evenly where running starts.
