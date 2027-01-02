# Assets

What the engine knows about artwork without touching a file or a texture: where each sprite sits in the atlas, how
it stands on its tile and how it is cut to be drawn in the right order.

```rust
use iso_engine_core::assets::{InkBox, ink_layout};
use iso_engine_core::projection::ScreenPoint;

let tree = InkBox { x: -0.25, y: -1.0, width: 0.5, height: 1.1 };
let place = ink_layout(ScreenPoint { x: 100.0, y: 200.0 }, tree, 64.0);

assert_eq!((place.x, place.y), (84.0, 136.0));
```

- **Template.** Artwork is drawn on a canvas `TEMPLATE_TILE_WIDTH` units wide. `measure_ink` reads the bounding box of
  the opaque pixels, and `ink_layout` puts that box back over the projected ground, at any zoom.
- **Manifest.** `AssetManifest` lists every sprite of an atlas; `validate_manifest` rejects unknown versions, repeated
  names and frames outside their texture or across two pages.
- **Pages.** Large atlases are split in pages of `ATLAS_PAGE_WIDTH` by `ATLAS_PAGE_ROWS`. `atlas_grid` joins them in
  one texture when the GPU allows it.
- **Lite atlas.** `lighten_manifest` swaps in half-size artwork for phones; `wants_lite_atlas` decides when.
- **Bands.** `footprint_band` slices a sprite that covers several cells, one slice per cell, so that a character can
  walk between them. `sway_band` and `wavy_bands` bend artwork in the wind.

Page sizes and the template are part of the file format, shared with `tools/iso_assets`, which renders artwork and packs
atlases, so they are compile-time values.
