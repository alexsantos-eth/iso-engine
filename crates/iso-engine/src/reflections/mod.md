# Reflections

What the water shows of whatever stands on its shore, swims in it or jumps over it.

```rust,no_run
use iso_engine::prelude::*;
use iso_engine::reflections::{Reflected, ReflectionSprite, ReflectionStyle, push_reflection};
use iso_engine::sprites::{ATLAS_TEXTURE, SpriteAtlas, SpriteDraw};
use iso_engine::water::WaterCell;

/// Queues a tree and, if there is water in front of it, its reflection.
fn push_tree(
    atlas: &SpriteAtlas,
    water_at: impl Fn(i32, i32) -> Option<WaterCell>,
    (ground, elevation, key): (ScreenPoint, f64, DrawKey),
    view: ProjectionConfig,
    queue: &mut Vec<SpriteDraw>,
) {
    let Some((frame, layout)) = atlas.standing("/trees/oak.png", ground, view.tile_width) else {
        return;
    };
    let sprite = ReflectionSprite { texture: ATLAS_TEXTURE, frame, layout, feet: ground, elevation, lift: 0.0 };
    push_reflection(&ReflectionStyle::DEFAULT, water_at, (&sprite, Reflected::Standing), view, queue);
    queue.push(SpriteDraw::whole(key, ATLAS_TEXTURE, frame, layout));
}
```

The reflection is cut to each cell of water, and sorts with it. So it never shows on land, and the ground in front of the
water covers it. The [scene shader](crate::scene) then shakes it with the waves.

- **`Reflected::Standing`** turns the same artwork upside down. It is right for what is thin where it touches the ground,
  such as a trunk or a character.
- **`Reflected::AsDrawn`** takes artwork made for the water. Use it for wide things, such as a house, whose front would be
  cut in two by the turn.
- **`lift`** is how high a jump is, so that the reflection sinks as the body rises.
- **Banks.** What stands blocks over the water is reflected at the waterline, without a gap.

A reflection can be seen when its sprite is above the screen. Ask `ReflectionStyle::may_show` before you leave one out.

To fade one in or out, call [`fade_reflection`](crate::sprites::SpriteDraw::fade_reflection) on what was queued.

## Configuration

`ReflectionStyle` has the colour, the layer, how far down the water is looked for and, in `smear`, how the water blurs it.
