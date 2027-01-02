use iso_engine_core::terrain::Material;
use iso_engine_core::world::WorldContent;

use super::{Actor, Engine, Ghost, Scenery, Sky};
use crate::blocks::BlockLook;
use crate::sprites::SpriteDraw;

/// The rules of a game, which the engine calls. Only `step` and `actors` are required.
pub trait Game {
    /// What the world is made of.
    type World: Scenery<Material: Material + Send + 'static>;
    /// How its ground looks: a [`BlockSet`](crate::blocks::BlockSet), or a look of your own.
    type Look: BlockLook<Material = <Self::World as WorldContent>::Material>;

    /// Reads the player, once per frame and before its steps. `seconds` is how long the last frame took.
    fn input(&mut self, _engine: &mut Engine<Self::World>, _seconds: f32) {}

    /// Moves everything one step. All steps last the same.
    fn step(&mut self, engine: &mut Engine<Self::World>);

    /// Who moves, where they are `alpha` of the way from the last step to the next.
    fn actors(&self, alpha: f64) -> Vec<Actor<'_>>;

    /// The light of the moment.
    fn sky(&self) -> Sky {
        Sky::DEFAULT
    }

    /// What is shown where it would go, such as something the player is about to build.
    fn ghosts(&self) -> Vec<Ghost<'_>> {
        Vec::new()
    }

    /// Queues anything else that belongs in the world, such as particles.
    fn draw(&self, _engine: &Engine<Self::World>, _queue: &mut Vec<SpriteDraw>) {}

    /// Draws the interface, over the finished picture and in pixels of the screen.
    fn interface(&mut self, _engine: &mut Engine<Self::World>) {}

    /// Whether the game has ended. Until then, the engine goes on.
    fn is_over(&self) -> bool {
        false
    }
}

#[cfg(test)]
#[path = "play.test.rs"]
pub(super) mod tests;
