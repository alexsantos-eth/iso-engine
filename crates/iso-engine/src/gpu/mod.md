# GPU

Loading shaders, and testing what they draw.

`load_glsl` makes a Macroquad material and returns a `ShaderError` instead of stopping the game: every effect of the
engine is optional, so a game can log the error and go on without that one.

Macroquad draws late, when the frame ends or the camera changes. Keep a material until then: load it once and hold it
with the rest of your game.

## Textures of alpha alone

`AlphaTexture` holds one byte per texel, for masks and shadows. Write parts of it with `write`, which returns `false` if
they do not fit. Shaders must read its alpha only: the other channels are not the same on the web and on the desktop.

## Testing what is drawn

Only one window can be open in a process, and tests run on many threads. `GpuSuite` solves it by running the test
binary again, just for one test, with a window. It is public so that your game can test its own drawing:

```rust,no_run
use iso_engine::gpu::{GpuSuite, check};
use iso_engine::macroquad::prelude::*;

async fn red_is_red() {
    clear_background(RED);
    let frame = get_screen_data();
    assert_eq!(frame.get_pixel(5, 5), RED);
}

// #[test]
fn drawing_works() {
    GpuSuite::DEFAULT.run("drawing_works", &[("red is red", || check(red_is_red()))]);
}
```

The name is the full path of the test, such as `render::tests::drawing_works`. Without a display the test is skipped; on
Linux, `xvfb-run -a cargo test` gives it one. Set `ISO_ENGINE_GPU_REQUIRED=1` in CI so that it cannot be skipped there.

## Configuration

| Field of `GpuSuite` | Sets |
| --- | --- |
| `child`, `required` | Names of the environment variables |
| `window` | Size of the window |
