use iso_engine_core::actors::RenderPosition;
use iso_engine_core::terrain::BasicMaterial;

use super::super::ActorArt;
use super::super::scenery::tests::Meadow;
use super::*;
use crate::blocks::BlockSet;

/// Someone who walks a cell per step, and only says what a game has to.
#[derive(Default)]
pub struct Stroll {
    pub steps: u32,
}

impl Game for Stroll {
    type World = Meadow;
    type Look = BlockSet<BasicMaterial>;

    fn step(&mut self, _: &mut Engine<Meadow>) {
        self.steps += 1;
    }

    fn actors(&self, alpha: f64) -> Vec<Actor<'_>> {
        let at = RenderPosition {
            x: f64::from(self.steps) + alpha,
            y: 0.0,
            elevation: 0.0,
            height: 0.0,
        };
        vec![Actor::new(ActorArt::Sprite("/hero.png"), at).followed()]
    }
}

#[test]
fn a_game_only_has_to_move_and_to_say_who_is_there() {
    let mut engine = Engine::new(super::super::EngineConfig::DEFAULT, Meadow).expect("valid steps");
    let mut game = Stroll::default();
    game.input(&mut engine, 0.1);
    game.step(&mut engine);
    game.interface(&mut engine);
    let mut queue = Vec::new();
    game.draw(&engine, &mut queue);
    assert!(queue.is_empty());
    assert_eq!(game.actors(0.5)[0].at.x, 1.5);
    assert_eq!(game.sky(), Sky::DEFAULT);
    assert!(!game.is_over());
}
