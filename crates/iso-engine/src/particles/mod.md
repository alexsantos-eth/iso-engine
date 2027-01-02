# Particles

Sparks, smoke, snow and light. This is how they look; `Swarm`, `Mote`, `Flight`, `Births` and `Scatter`, which are also
here, are how they [live](iso_engine_core::particles). The engine brings no effects: a fire or a snowfall is a few lines
of your game on top of this.

```rust
use iso_engine::particles::{AirPoint, Flight, Mote, Scatter, SparkStyle, Swarm, cube_draw, tone};
use iso_engine::projection::ProjectionConfig;
use iso_engine::scene_order::scene_key;
use iso_engine::sprites::SpriteDraw;

#[derive(Clone, Copy, PartialEq)]
enum Kind { Spark, Smoke }

/// Queues a fire's sparks as light and its smoke as little clouds.
fn collect(swarm: &Swarm<Kind>, view: ProjectionConfig, queue: &mut Vec<SpriteDraw>) {
    for mote in swarm {
        let key = scene_key(mote.at.x, mote.at.y, 0.0, 3, view.tile_height);
        let shown = mote.fade(350.0) as f32;
        match mote.kind {
            Kind::Spark => {
                let tones = (tone(0xffe08a, 1.0), tone(0xffa638, 1.0));
                SparkStyle::DEFAULT.push(key, (mote.at, 0.02), tones, shown, view, queue);
            }
            Kind::Smoke => {
                let size = 0.05 + 0.15 * mote.spent();
                let greys = [0xc2bbb4, 0xa59e97, 0x8a847e].map(|grey| tone(grey, 0.4 * shown));
                queue.push(cube_draw(key, (mote.at, size), greys, view).cloud());
            }
        }
    }
}

let view = ProjectionConfig {
    tile_width: 64.0,
    tile_height: 32.0,
    elevation_step: Some(20.0),
    origin_x: 0.0,
    origin_y: 0.0,
};
let mut swarm = Swarm::new(100);
let mut scatter = Scatter::new(7);
for kind in [Kind::Spark, Kind::Smoke] {
    swarm.throw(Mote {
        kind,
        at: AirPoint { x: 2.0, y: 3.0, height: 0.4 },
        speed: [0.0, 0.0, scatter.range(0.4, 0.9)],
        age_ms: 0.0,
        life_ms: 1000.0,
        phase: scatter.unit(),
    });
}
swarm.fly(400.0, &Flight::DEFAULT);
let mut queue = Vec::new();
collect(&swarm, view, &mut queue);
assert_eq!(queue.len(), 4, "a halo, a streak and a point, and a cloud");
```

## What there is to draw

| | What it is |
| --- | --- |
| `cube_draw` | A lump of matter: dust, a drop. Add `.cloud()` for smoke, and `.lit(strength)` for the light of the scene to shade it |
| `SparkStyle` | A spark: a halo, a streak under it and a bright point |
| `BallStyle` | A ball of light with a brighter crown. Several of them, one over another, make a flame |
| `ShineStyle` | Something that shines on its own, with its halo |
| `GlowShapes` | The shapes all of them are cut from: `dot`, `spot`, `star` and `flake`, for looks of your own |

`push_glow` queues shapes as light, which whatever stands in front hides.

## By day and by night

At night the scene is darkened by the last pass, and light should not be. Queue it in a list of its own and draw that
list after the pass. By day nothing darkens the scene, so `light_by_day` moves what you queued into it, where it also
gets the depth of field.

## Configuration

Every style is a struct with a `DEFAULT`, and holds the `GlowShapes` it is cut with:

```rust
use iso_engine::macroquad::prelude::Color;
use iso_engine::particles::SparkStyle;

const FROST: SparkStyle = SparkStyle {
    halo: 6.0,
    halo_tone: Color::new(0.5, 0.8, 1.0, 0.3),
    ..SparkStyle::DEFAULT
};
assert_eq!(FROST.point, SparkStyle::default().point);
```

The blobs and clouds of `cube_draw` are shaped by the `clumps` of [`SpriteConfig`](crate::sprites::SpriteConfig).
