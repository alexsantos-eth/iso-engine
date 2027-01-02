# Sprites

The atlas on the GPU and the queue everything in the scene is drawn from. A game queues what stands, lies, glows or
floats in any order; the queue sorts it and draws it.

```rust,no_run
use iso_engine::assets::AssetManifest;
use iso_engine::macroquad::prelude::Texture2D;
use iso_engine::projection::ScreenPoint;
use iso_engine::scene_order::scene_key;
use iso_engine::sprites::{ATLAS_TEXTURE, SpriteAtlas, SpriteDraw, draw_sorted};

fn draw(page: Texture2D, manifest: &AssetManifest) {
    let mut atlas = SpriteAtlas::new(vec![page], vec![(0, 0)], Vec::new(), manifest);
    let ground = ScreenPoint { x: 400.0, y: 300.0 };
    let mut queue = Vec::new();
    if let Some((frame, layout)) = atlas.standing("/trees/oak.png", ground, 64.0) {
        let key = scene_key(2.0, 3.0, 0.0, 3, 32.0);
        queue.push(SpriteDraw::whole(key, ATLAS_TEXTURE, frame, layout));
    }
    draw_sorted(&mut atlas, None, &mut queue);
}
```

## The atlas

`SpriteAtlas` joins textures and [manifest](crate::assets). Each page of the atlas comes with its origin, because several
pages can share a texture; sprites that share one are drawn in one batch. Sheets of poses are textures of their own and
can arrive later, with `add_sheets`.

`asset` tells what the manifest says of a sprite: its frame, its texture, where it stands on a tile and how it sways in the
[wind](crate::wind).

Call `measure_cover` once with the pixels of the atlas before you drop them. It remembers where each sprite is solid, for
[seeing through](crate::scene_order::OcclusionFades) what hides the player.

One sprite has to be plain white: `SpriteConfig::white_patch`. Shadows, light and particles are cut from it, so they do
not break the batch.

## The queue

`SpriteDraw` is a `DrawKind`, the [key](crate::scene_order::DrawKey) it sorts by and the
[focus](crate::presentation::Focus) the depth of field reads. It has a constructor for each kind:

| Kind | Made with | What it is |
| --- | --- | --- |
| Sprites | `whole`, `tinted`, `band`, `leaning` | Artwork, a slice of it for one cell, or artwork on a tilted quad |
| Shaded sprites | `shaded`, `shaded_band` | The same under the shadows of a `ShadeLattice` |
| Shadows | `ground_shadow`, `face_shadow`, `silhouette`, `ground_ellipse` | Baked ones, and those of moving bodies |
| Water | `water`, `foam`, `wall_foam`, `reflection` | A cell of water and what it mirrors |
| Particles | `voxel`, then `lit`, `cloud` or `cloud_seeded` | Round blobs and little clouds |
| Light | `glow`, then `hidden_by_scene` | Flames, sparks and windows |

`draw_sorted` takes the material of the scene, or `None` to draw everything plain. Ground shadows and water need the
material: without one, water is left out. `draw_depth` draws the same queue as depths on a
[`DepthMap`](crate::presentation::DepthMap).

Light can be covered in two ways. With a depth map, give the atlas a [`GlowMaterial`](crate::lights::GlowMaterial) and call
`aim_glow` each frame: it is covered pixel by pixel. Without one, `hide_behind_scene` darkens the corners that fall
behind a sprite.

## Writing a scene shader

Each vertex tells the shader what it is in its `normal`. The values are in [`marks`](crate::sprites::marks), with the function that builds a
vertex. [`scene`](crate::scene) is the shader of the engine; one of your own that ignores the marks still draws every sprite.

## Configuration

`SpriteConfig`, given to `SpriteAtlas::with_config`, sets the white sprite, the inset of the frames, the ripple of
reflections, the layer of what can hide a light and the corners of a soft shadow. Its `clumps` are the shapes of
particles: how round they are and how many different clouds there are.

```rust
use iso_engine::sprites::{ClumpConfig, SpriteConfig};

const SPRITES: SpriteConfig = SpriteConfig {
    clumps: ClumpConfig { segments: 6, ..ClumpConfig::DEFAULT },
    ..SpriteConfig::DEFAULT
};
assert_eq!(SPRITES.ripple, SpriteConfig::default().ripple);
```
