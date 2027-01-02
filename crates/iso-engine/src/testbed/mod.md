# Testbed

Play a game from a file and get pictures back. The [core guide](iso_engine_core::testbed) says what goes in the file;
here is how a game plays it.

Implement [`Scripted`](crate::testbed::Scripted) next to your [`Game`](crate::game::Game). Only `put_player` and `play` are required:

```rust,no_run
use iso_engine::blocks::BlockSet;
use iso_engine::prelude::*;
use iso_engine::testbed::{NoActions, PlainScene, SceneFile, ScriptInput, Scripted};

struct Hike {
    hero: Walker,
}

impl Game for Hike {
    type World = TerrainGenerator;
    type Look = BlockSet<BasicMaterial>;

    fn step(&mut self, engine: &mut Engine<Self::World>) {
        WalkerConfig::DEFAULT.step(&mut self.hero, &engine.land, &mut NoMoves, 1);
    }

    fn actors(&self, alpha: f64) -> Vec<Actor<'_>> {
        let at = self.hero.render_position(alpha);
        vec![Actor::new(ActorArt::Sprite("/hero.png"), at).followed()]
    }
}

impl Scripted for Hike {
    type Scene = PlainScene;

    fn put_player(&mut self, engine: &mut Engine<Self::World>, cell: WorldCoord) -> Result<(), String> {
        let at = GridPoint { x: f64::from(cell.x), y: f64::from(cell.y) };
        self.hero = WalkerConfig::DEFAULT.spawn(&engine.land, at);
        Ok(())
    }

    fn play(&mut self, _: &mut Engine<Self::World>, input: ScriptInput, _: &[NoActions]) -> Result<(), String> {
        (self.hero.walk, self.hero.running) = (input.walk, input.run);
        if input.jump {
            WalkerConfig::DEFAULT.jump(&mut self.hero);
        }
        Ok(())
    }
}

async fn start(engine: Engine<TerrainGenerator>, artwork: Artwork<BlockSet<BasicMaterial>>, hike: Hike) {
    match SceneFile::from_args() {
        Ok(None) => {
            engine.run(artwork, hike).await;
        }
        Ok(Some(file)) => {
            engine.run_scene(artwork, hike, &file).await;
        }
        Err(error) => eprintln!("{error}"),
    }
}
```

Then start the game with a scene. Without a screen, as in CI, `xvfb-run -a` gives it one:

```sh
cargo run --example game -- --scene crates/iso-engine/examples/game/scenes/evening.json
```

The [game example](https://github.com/alexsantos-eth/iso-engine/blob/main/crates/iso-engine/examples/game/scene.rs) has
steps and moments of the day of its own.

## What to expect

- The shots and `report.json` go to the folder the scene names. The same [`Report`](crate::testbed::Report) comes back from `run_scene`, for a test
  to look at.
- A shot has the interface in it, as the player would see it.
- What could not be done, such as an edit with something in the way, goes to the `notes` of the report and the scene goes
  on. Your game adds its own by giving an error.
- A frame lasts one step of the game, whatever it takes to draw. Use the time the engine gives you, and not that of the clock,
  or what you animate will look different each time. `settle` takes more or fewer frames depending on the machine, and the water
  and the wind go on meanwhile.
- Do not read a save, nor write one, when there is a scene: it has to start the same every time.
- A browser has no arguments, so there are no scenes there.

## In a loop of your own

A game with its own loop takes its frames from a [`SceneRun`](crate::testbed::SceneRun), as the core guide says.
`SceneFile::keep_shot` keeps what is on screen, and `SceneFile::keep_report` writes what it came to.

## Edits of your own

[`SceneEdit`](crate::testbed::SceneEdit) covers the ground and what stands on it, under the same rules as an [editor](crate::maker). For more, such as the colour of a cell, implement [`LandEdit`](crate::testbed::LandEdit) for a type
of yours and name it in your [`SceneKind`](crate::testbed::SceneKind).
