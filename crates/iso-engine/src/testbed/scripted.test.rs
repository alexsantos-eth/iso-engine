use iso_engine_core::testbed::PlainScene;

use super::*;
use crate::game::EngineConfig;
use crate::game::play::tests::Stroll;
use crate::game::scenery::tests::{Meadow, at};

/// Only what a game has to say.
impl Scripted for Stroll {
    type Scene = PlainScene;

    fn put_player(&mut self, _: &mut Engine<Meadow>, cell: WorldCoord) -> Result<(), String> {
        self.steps = u32::try_from(cell.x).map_err(|error| error.to_string())?;
        Ok(())
    }

    fn play(
        &mut self,
        _: &mut Engine<Meadow>,
        _: ScriptInput,
        _: &[iso_engine_core::testbed::NoActions],
    ) -> Result<(), String> {
        Ok(())
    }
}

#[test]
fn a_game_only_has_to_place_its_player_and_listen() {
    let mut engine = Engine::new(EngineConfig::DEFAULT, Meadow).expect("valid steps");
    let mut game = Stroll::default();
    assert_eq!(game.put_player(&mut engine, at(4, 0)), Ok(()));
    assert_eq!(game.play(&mut engine, ScriptInput::NONE, &[]), Ok(()));
    let scene = Scene::parse("{}").expect("a valid scene");
    assert_eq!(game.open_scene(&mut engine, &scene), Ok(()));
    let error = game.pin_phase(&mut engine, &"dusk".to_owned());
    assert!(error.expect_err("it has no day").contains("no moments"));
    let mut report = Report::default();
    game.complete_report(&engine, &mut report);
    assert_eq!(report, Report::default());
}
