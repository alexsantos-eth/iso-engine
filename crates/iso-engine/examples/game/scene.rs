//! What a file can tell the game to do, to see it without playing.

use iso_engine::guide::Lessons;
use iso_engine::macroquad::prelude as mq;
use iso_engine::prelude::*;
use iso_engine::testbed::{
    NoExtras, Report, Scene, SceneAction, SceneEdit, SceneFile, SceneKind, ScriptInput, Scripted,
};
use serde::Deserialize;

use super::building::Hands;
use super::{Forest, HERO, Hunt, WOOD, spawn_near, stacks};

/// The scenes of this game.
#[derive(Clone, Debug, PartialEq)]
pub struct HuntScene;

/// A moment of its day.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Moment {
    Noon,
    Evening,
}

/// What only this game knows how to do. None of it takes time.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Act {
    /// Puts wood in the bag.
    Wood(u32),
    /// Fells the tree beside the player.
    Fell,
    /// Takes a lamp in hand, or puts up the one they have.
    Build,
    /// Puts away the lamp in hand.
    Away,
}

impl SceneAction for Act {}

impl SceneKind for HuntScene {
    type Extras = NoExtras;
    type Action = Act;
    type Edit = SceneEdit;
    type Phase = Moment;
}

/// The scene the game was started with. One that cannot be read ends it, and says why.
pub fn asked() -> Option<SceneFile<HuntScene>> {
    SceneFile::from_args().unwrap_or_else(|error| {
        mq::error!("{}", error);
        std::process::exit(1)
    })
}

impl Scripted for Hunt {
    type Scene = HuntScene;

    fn open_scene(&mut self, _: &mut Engine<Forest>, _: &Scene<HuntScene>) -> Result<(), String> {
        // Whoever looks at a scene knows the keys.
        self.school.learnt = Lessons::all();
        Ok(())
    }

    fn put_player(&mut self, engine: &mut Engine<Forest>, cell: WorldCoord) -> Result<(), String> {
        let (x, y) = (f64::from(cell.x), f64::from(cell.y));
        self.hero = spawn_near(engine, GridPoint { x, y });
        if self.cell() == cell {
            return Ok(());
        }
        Err(format!(
            "no room at {cell:?}; the player is at {:?}",
            self.cell()
        ))
    }

    fn play(
        &mut self,
        engine: &mut Engine<Forest>,
        input: ScriptInput,
        actions: &[Act],
    ) -> Result<(), String> {
        self.hero.walk = input.walk;
        self.hero.running = input.run;
        if input.jump {
            HERO.jump(&mut self.hero);
        }
        let mut hands = Hands::default();
        for action in actions {
            match *action {
                Act::Wood(amount) => {
                    self.carried.inventory.add(WOOD, amount, &stacks);
                }
                Act::Fell => hands.fell = true,
                Act::Build => hands.build = true,
                Act::Away => hands.put_away = true,
            }
        }
        self.play_frame(engine, hands, (engine.time.step_ms / 1000.0) as f32);
        Ok(())
    }

    fn pin_phase(&mut self, _: &mut Engine<Forest>, moment: &Moment) -> Result<(), String> {
        self.day_stands = true;
        self.of_day = match moment {
            Moment::Noon => 0.3,
            Moment::Evening => 0.7,
        };
        Ok(())
    }

    fn complete_report(&self, _: &Engine<Forest>, report: &mut Report) {
        report.phase = if self.of_day < 0.6 { "noon" } else { "evening" }.to_owned();
        let bag = self.carried.inventory.count(WOOD);
        report.extras.insert("wood".to_owned(), bag.into());
    }
}
