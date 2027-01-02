# Scene

The shader everything in the world is drawn with. It lights sprites with their normal maps, lays baked shadows in the
colour of the hour, thins out what hides the player and paints the water.

```rust,no_run
use iso_engine::macroquad::prelude::*;
use iso_engine::prelude::ProjectionConfig;
use iso_engine::scene::{SceneConfig, SceneLight, SceneMaterial, SceneWater};
use iso_engine::sprites::{SpriteAtlas, SpriteDraw, draw_sorted};
use iso_engine::water::Wake;

fn draw(atlas: &mut SpriteAtlas, scene: &SceneMaterial, view: ProjectionConfig, queue: &mut [SpriteDraw]) {
    let light = SceneLight {
        sun: vec3(0.55, 0.15, 0.8),
        moon: 0.0,
        relief: 1.0,
        shade: Color::new(0.1, 0.12, 0.3, 0.3),
        lamps: None,
    };
    scene.set_light(&light, (screen_width(), screen_height()));
    let wake = Wake::default().points();
    scene.set_water(&SceneWater { seconds: get_time() as f32, wake: &wake, view, level: -1.0 });
    draw_sorted(atlas, Some(scene.material()), queue);
}

fn load(shadow_map: &Texture2D) -> Option<SceneMaterial> {
    SceneMaterial::load(SceneConfig::DEFAULT, shadow_map)
        .inspect_err(|error| warn!("drawing without light: {}", error))
        .ok()
}
```

Load it once and keep it. Without it, `draw_sorted` still draws every sprite, as it was painted and with no water.

## Normal maps

Artwork is painted without a sun, and a normal map says where each pixel faces. Its axes are those of the ground: red is
right (`+x`), green is left (`+y`) and blue is up. A pixel whose normal has no alpha is drawn as painted.

- **Pages of the atlas.** The colours take the top two thirds of a page and the normals the rest, at half the size:
  what is at `(x, y)` has its normal at `(x / 2, 2/3 of the page + y / 2)`. When several pages share a texture, tell
  `set_page_uv` how much of it each one takes.
- **Sheets of poses.** The colours take the left half and the normals the right one, at the same size. Draw them with
  [`marks::SHEET_NORMALS`](crate::sprites::marks::SHEET_NORMALS).

## The light

`SceneLight` is the light of a frame: take `sun` and `shade` from your day cycle, and `lamps` from the
[`LightMap`](crate::lights::LightMap) after `paint_aim`. A lamp warms the faces that look at it, or cools them if it is
`cold`, and darkens the others.
A game without lamps passes `None`, which is cheaper.

Shadows are read from the alpha of the texture given to `load`. A game with none passes a transparent pixel.

## The water

The shader paints water from its place in the world, so cells match without a texture. `SpriteDraw::water` is the top of
a cell, `SpriteDraw::foam` the foam over it, drawn after the reflections, and `SpriteDraw::wall_foam` the wave on a
bank. Their distance to the shore comes from a [`ShoreField`](crate::water::ShoreField).

A [`Wake`](crate::water::Wake) is what a swimmer or a boat leaves behind. Advance it each frame and pass its `points`.

The shadows it lays come from the texture given to `load`: the one of [`BakedShadows`](crate::shadows::BakedShadows), or
any other with shadows in its alpha.

## Clouds

`CloudShadows` lays drifting shadows over the picture. Draw it after the scene and before the lights. Its texture is
white, with the clouds in its alpha, and has to match at its edges.

## Configuration

`SceneConfig` is fixed when the shader is loaded, because its values are written into it:

- `light`, a `ShadingConfig`: the light in shade, the moon and the fires.
- `water`, a `WaterLook`: the colours, the foam and the glints.
- `lights` and `ripple` must be those of your [`LightMapConfig`](crate::lights::LightMapConfig) and
  [`SpriteConfig`](crate::sprites::SpriteConfig).

`CloudConfig`, given to `CloudShadows::with_config`, sets the size, the darkness and the speed of the clouds.

```rust
use iso_engine::scene::{SceneConfig, WaterLook};

const LAVA: SceneConfig = SceneConfig {
    water: WaterLook { shallow: [1.0, 0.7, 0.2], middle: [0.9, 0.3, 0.1], deep: [0.5, 0.05, 0.05], ..WaterLook::DEFAULT },
    ..SceneConfig::DEFAULT
};
assert_eq!(LAVA.light, SceneConfig::default().light);
```
