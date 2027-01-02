# Loading

Everything between opening the game and playing it, except how it looks, which is yours.

```rust,no_run
use iso_engine::loading::{Progress, TipsConfig, draw_while};
use iso_engine::macroquad::prelude::*;

async fn load_all() { /* … */ }

async fn start() {
    let tips = ["Raising the hills", "Filling the lakes"];
    let mut bar = Progress::default();
    draw_while(load_all(), || {
        let full = bar.advance(0.5, get_frame_time());
        clear_background(BLACK);
        draw_rectangle(20.0, 60.0, 300.0 * full, 16.0, GOLD);
        draw_text(tips[TipsConfig::DEFAULT.index(tips.len(), get_time())], 20.0, 40.0, 24.0, WHITE);
    })
    .await;
}
```

- `draw_while` draws once a frame while something loads. A browser keeps nothing on the screen between frames.
- `Progress` is a bar that never stands still: it runs to what has really loaded, creeps when nothing new comes and is only
  full at the end.
- `TipsConfig` says which line to show. They come out of order, and all of them before any repeats.

When it ends, ask for a tap: see [`audio`](crate::audio).

## Files at the same time

Files that come together instead of one after another. In a browser each file is a request, and waiting for one before
asking for the next can turn two seconds into twenty.

```rust
use iso_engine::loading::{DEFAULT_GROUP, load_together};
use iso_engine::macroquad::prelude::*;

async fn pictures(paths: &[&str]) -> Vec<Result<Texture2D, iso_engine::macroquad::Error>> {
    load_together(paths.iter().map(|path| load_texture(path)), DEFAULT_GROUP).await
}
```

- `load_together` gives the results in the order of what was asked, whatever came first.
- It asks for `at_once` files, waits for all of them and asks for the next ones. Phones do badly with hundreds of
  requests at a time.
- `load_both` waits for two things of different kinds, such as the pictures and the sounds.

They take any future, so they also work for files of your own.
