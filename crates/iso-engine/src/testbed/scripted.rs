use iso_engine_core::grid::WorldCoord;
use iso_engine_core::testbed::{Report, Scene, SceneKind, ScriptInput};

use super::LandEdit;
use crate::game::{Engine, Game};

/// A game that can play a scene on its own. Its errors go to the notes of the report.
pub trait Scripted: Game {
    /// What its scenes may say: [`PlainScene`](super::PlainScene), or a kind of its own.
    type Scene: SceneKind<Edit: LandEdit<Self::World>>;

    /// Puts the player on `cell`. The camera goes with them.
    fn put_player(
        &mut self,
        engine: &mut Engine<Self::World>,
        cell: WorldCoord,
    ) -> Result<(), String>;

    /// Does in a frame what the script says, in place of [`Game::input`].
    fn play(
        &mut self,
        engine: &mut Engine<Self::World>,
        input: ScriptInput,
        actions: &[<Self::Scene as SceneKind>::Action],
    ) -> Result<(), String>;

    /// Goes to a moment of the day and stays there.
    fn pin_phase(
        &mut self,
        _engine: &mut Engine<Self::World>,
        _phase: &<Self::Scene as SceneKind>::Phase,
    ) -> Result<(), String> {
        Err("this game has no moments of the day to go to".to_owned())
    }

    /// Gets ready for `scene`, before its edits: here go the fields that only this game knows.
    fn open_scene(
        &mut self,
        _engine: &mut Engine<Self::World>,
        _scene: &Scene<Self::Scene>,
    ) -> Result<(), String> {
        Ok(())
    }

    /// Adds to `report` what only the game knows, such as the moment of the day or what the player has.
    fn complete_report(&self, _engine: &Engine<Self::World>, _report: &mut Report) {}
}

#[cfg(test)]
#[path = "scripted.test.rs"]
mod tests;
