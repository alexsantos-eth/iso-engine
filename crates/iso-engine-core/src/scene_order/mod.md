# Scene order

Who is drawn over whom, and what happens when something hides the character.

```rust
use iso_engine_core::scene_order::{DrawKey, compare_draw_keys};
use std::cmp::Ordering;

let ground = DrawKey { depth: 10.0, layer: 0 };
let player = DrawKey { depth: 10.0, layer: 3 };

assert_eq!(compare_draw_keys(&ground, &player), Ordering::Less, "the ground is drawn first");
```

- `get_draw_depth` gives the depth of a sprite from where it stands on the ground. Terrain, entities and characters
  must share this one key, or they stop sorting against each other.
- `CoverMask` remembers where a sprite is solid, so that the empty corner of a tree top does not count as cover.
- `OcclusionFades` fades sprites out while they hide the subject and back in afterwards.
- The `CHUNK_*` constants are the default streaming budget: how many chunks are loaded, kept and shown around the view.

## Configuration

`OcclusionConfig` sets the length of the fade, how much of an occluder remains, how much cover counts as hiding and
the resolution of the masks:

```rust
use iso_engine_core::scene_order::{OcclusionConfig, OcclusionFades};

let mut fades = OcclusionFades::with_config(OcclusionConfig {
    fade_ms: 80.0,
    opacity: 0.2,
    ..OcclusionConfig::DEFAULT
});
fades.begin(80.0);
assert!((fades.opacity("oak", true) - 0.2).abs() < 1e-9);
```
