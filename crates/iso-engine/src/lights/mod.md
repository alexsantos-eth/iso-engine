# Lights

Lamps, windows and the light they throw on the scene. A hundred pixels lit by eight lamps are not eight hundred sums:
the light is worked out once in two small maps, and the shaders read them.

```rust
use iso_engine::lights::{LampConfig, LampSpot, night_share};
use iso_engine::presentation::PhaseGrade;
use iso_engine::macroquad::prelude::Color;
use iso_engine::projection::ProjectionConfig;

let camp = LampSpot { x: 2.0, y: 3.0, ground: 0.0, light: 1.0, steady: false, cold: false };
let view = ProjectionConfig {
    tile_width: 64.0,
    tile_height: 32.0,
    elevation_step: Some(20.0),
    origin_x: 400.0,
    origin_y: 300.0,
};
let day = PhaseGrade::NEUTRAL;
let night = PhaseGrade { tint: Color::new(0.3, 0.4, 0.7, 1.0), ..day };

let config = LampConfig::DEFAULT;
let lamps = config.lamps(&[camp], 0.0, view, config.response(&night), (800.0, 600.0));
assert_eq!(lamps.len(), 1);
assert!(config.response(&night) > config.response(&day), "a fire shows at night");
assert_eq!(night_share(&night, &day, &night), 1.0);
```

## From a lamp to the screen

1. List the `LampSpot`s of your world: where they burn, how strongly, and whether they flicker.
2. `LampConfig::response` says how much they show under the colour of the moment, and `LampConfig::lamps` puts the
   nearest ones on the screen. Those that come in from outside fade in.
3. `LightMap::paint_glow` paints the pool on the ground, the halo and the bloom. Hand the map to the
   [last pass](crate::presentation) in `FrameLook::lamps`, or `None` when there is nothing lit.
4. `LightMap::paint_aim` paints where the light comes from, for a shader that lights the sides that face it. `Lamp::dimmed`
   and `night_share` make it grow with the night.

Two lamps together are as bright as the stronger one, never as their sum, so a village does not burn white.

## Windows and doors

A `PaneLight` shines out of a wall and never back into it. The patch of light it lays on the ground is a mesh of your
game, drawn on a `GlowTarget` with the `GlowMaterial`. What stands in front covers it, thanks to the depth map. Put
`depth_span` of its stamp in the `normal` of each vertex, and the target in `FrameLook::glow`.

## Configuration

| Type | Sets |
| --- | --- |
| `LampConfig` | How many lamps, their reach, strength by day and night, flicker |
| `LightMapConfig` | Size of the maps, shape of the halo and the bloom |
| `FireLook` in `presentation` | Colours and strength on the screen |

The ranges of `LightMapConfig` say how strong a light fits in the maps. Raise them if yours are much stronger than a
campfire, and give the same configuration to `GradeConfig::lights`.
