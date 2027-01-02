# Loading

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
