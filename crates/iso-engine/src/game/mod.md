# Game

The loop of a game. You say what the world is made of and what happens in a step; the engine makes the world around the
player, moves the camera, keeps the time and draws all of it, with its shadows, its lamps, its wind and its water.

```rust,no_run
use iso_engine::blocks::BlockSet;
use iso_engine::macroquad::prelude::{KeyCode, is_key_down, is_key_pressed};
use iso_engine::prelude::*;

/// The rules: someone who walks over the hills.
struct Hike {
    hero: Walker,
}

impl Game for Hike {
    type World = TerrainGenerator;
    type Look = BlockSet<BasicMaterial>;

    fn input(&mut self, _: &mut Engine<Self::World>, _seconds: f32) {
        let up = is_key_down(KeyCode::W);
        self.hero.walk = ScreenDirections { up, ..Default::default() }.on_ground();
    }

    fn step(&mut self, engine: &mut Engine<Self::World>) {
        WalkerConfig::DEFAULT.step(&mut self.hero, &engine.land, &mut NoMoves, 1);
    }

    fn actors(&self, alpha: f64) -> Vec<Actor<'_>> {
        let at = self.hero.render_position(alpha);
        vec![Actor::new(ActorArt::Sprite("/hero.png"), at).followed()]
    }

    fn is_over(&self) -> bool {
        is_key_pressed(KeyCode::Escape)
    }
}

async fn play(artwork: Artwork<BlockSet<BasicMaterial>>) {
    let hills = TerrainGenerator::new(TerrainConfig::default()).expect("valid hills");
    let mut engine = Engine::new(EngineConfig::DEFAULT, hills).expect("valid steps");
    engine.land.make_around(WorldCoord { x: 0, y: 0 });
    let hero = WalkerConfig::DEFAULT.spawn(&engine.land, GridPoint { x: 0.0, y: 0.0 });
    engine.run(artwork, Hike { hero }).await;
}
```

The [game example](https://github.com/alexsantos-eth/iso-engine/blob/main/crates/iso-engine/examples/game/main.rs) goes
on from here to a whole game: things to find, animals, a day that ends and a save.

## What you say

| Type | What it says |
| --- | --- |
| `WorldContent` | The ground and where things stand; see [`world`](crate::world). A `TerrainGenerator` is enough to start |
| `Scenery` | The artwork of each entity, its cells, what it blocks, the light it gives and what the water shows of it |
| `Artwork` | The atlas and how the blocks of the ground look, such as a [`BlockSet`](crate::blocks::BlockSet) |
| `Game` | What happens. Only `step` and `actors` are required |
| `Sky` | The light of the moment. When it changes, the picture fades to the new one |

An entity of several cells has to answer for all of them in `WorldEntity::covers` too.

## A frame

1. `Game::input`, once: read the keys, the fingers or the mouse.
2. `Game::step`, as many times as the time that went by asks for, and none while `engine.time.paused`.
3. `Game::actors`, with how far it is from the last step to the next, so that movement is smooth at any speed.
4. The camera goes after the actor made with `followed`, and the world after it, a little per frame.
5. `Game::draw`: queue what the engine does not know of, such as [`particles`](crate::particles). `engine.view()` says
   where things are. There, cells are counted from their corner, so add a half to the position of an actor.
6. The picture, and over it `Game::interface`, in pixels of the screen.

## Light, water and wind

- **Lamps.** Give an entity a `Shine` in `Scenery::shine`, or an actor one with `Actor::shining`. The night makes them
  stronger: that is `Sky::night` and a darker tint in `Sky::grade`. What has a solid shape in `Artwork::with_volumes` throws
  a shadow next to them. The nearest `lamps.max` to the middle of the screen count.
- **Light of your own.** A glow queued in `Game::draw`, such as a spark or the light of a window, is drawn apart and hidden
  by what stands in front of it.
- **Reflections.** The water shows who moves and what stands on one cell. Something wider needs artwork drawn for the
  water: name it with `Mirrored::Artwork`.
- **Wind.** It sways the artwork that has a `sway` in the manifest. `Scenery::wind_at` says where it blows less.

## What is not there yet

`Game::ghosts` shows things see-through where they would go, with the edge of their cells, in white where they fit and in
red where they do not. `Land::room_for` says whether they do. With [`building`](crate::building) the player chooses where:

```rust
use iso_engine::building::Placing;
use iso_engine::footprint::{Footprint, FootprintAxis};
use iso_engine::game::Ghost;

fn in_hand(hut: &Placing<&'static str>) -> Ghost<'static> {
    Ghost {
        source: Some(hut.plan),
        cell: hut.cell,
        footprint: Footprint::new(hut.size.0, hut.size.1, FootprintAxis::X),
        fits: hut.fits,
    }
}
```

Give it no `source` to show its cells alone, as for a road.

## Sound

The engine knows where the player is, so it can tell how loud something is. The [`Mixer`](crate::audio::Mixer) is yours:

```rust,no_run
use iso_engine::audio::Mixer;
use iso_engine::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Waves;

fn listen(engine: &Engine<TerrainGenerator>, mixer: &mut Mixer<&'static str, (), Waves>, elapsed_ms: f64) {
    let waves = engine.loudness_of(|column| column.surface == BasicMaterial::Water);
    mixer.ease_bed(Waves, waves, elapsed_ms);
    mixer.play_at("bell", engine.loudness(GridPoint { x: 4.0, y: 2.0 }));
}
```

Ask for the first tap before `Engine::run`, or a browser stays silent: see [`audio`](crate::audio#the-first-tap).

## The world in play

`engine.land` is what there is around the player. It works as the [`Ground`](crate::actors::Ground) that actors walk on.

- `entity_at`, `put` and `take` are for what stands on it, and `edit` for the ground. Shadows and shores follow.
- What the player leaves behind is let go and comes back as they left it.
- `put_back` restores a whole chunk, and `dressing` has the colours and tops chosen in an [editor](crate::maker).
- `save` gives as one value the chunks that were changed, with what the game adds; keep it with
  [`device::Storage`](crate::device::Storage). `load` goes before `make_around`. The other chunks are made again, so a new
  version of your game that makes them another way changes them. A changed chunk takes some 100 kB, and a browser
  keeps about 5 MB.
- `entities_around` lists what stands near a cell, for a map or to look for something.
- `engine.cell_under` tells which cell the mouse is on, also on a hill.

```rust
use iso_engine::prelude::*;
use serde_json::json;

let hills = || TerrainGenerator::new(TerrainConfig::default()).expect("valid hills");
let here = WorldCoord { x: 0, y: 0 };

let mut engine = Engine::new(EngineConfig::DEFAULT, hills())?;
engine.land.make_around(here);
engine.land.edit(here, 3, BasicMaterial::Bare).expect("it was just made");
let save = engine.land.save(json!({ "coins": 7 }), json!({}));

let mut again = Engine::new(EngineConfig::DEFAULT, hills())?;
again.land.load(&save);
again.land.make_around(here);
assert_eq!(again.land.column_at(here).map(|column| column.elevation), Some(3));
assert_eq!(save.player["coins"], 7);
# Ok::<(), iso_engine::simulation::InvalidStepperOptions>(())
```

## Seeing it without playing

A game that implements [`Scripted`](crate::testbed::Scripted) plays what a file says and keeps pictures of it: give
`Engine::run_scene` what `run` takes, and the scene. See [`testbed`](crate::testbed).

The water and the lamps go by the clock of the engine, `engine.clock_ms()`, so they look the same each time a scene is
played. What you animate will too, if it goes by that clock.

## Configuration

`EngineConfig` has the configuration of every system in one place. Change what you want and leave the rest:

```rust
use iso_engine::prelude::*;

let mut config = EngineConfig::DEFAULT;
config.camera.limits.max_zoom = 4.0;
config.depth_of_field = false;
```

## What it does not do yet

The light of a window does not shape what it falls on, the loop has no clouds and takes no screen effect of
your own. For those, write a loop with the other modules. A device that cannot load a shader plays without what that shader draws, and a warning says so.
