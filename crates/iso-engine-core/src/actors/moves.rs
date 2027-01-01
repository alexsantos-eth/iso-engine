use super::walker::Walker;

/// The pace of a special move, in columns per tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gait {
    /// Most columns covered in a tick.
    pub step: f64,
    /// Speed gained each tick.
    pub accel: f64,
    /// Speed lost each tick once it lets go.
    pub brake: f64,
}

/// A push upwards, such as the one of a jetpack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lift {
    /// Blocks per tick gained each tick.
    pub thrust: f64,
    /// Fastest rise, in blocks per tick.
    pub speed: f64,
    /// Blocks over the last ground stood on where it stops.
    pub max_height: f64,
}

/// The moves of a game's own, such as swimming or flying, over the ones every [`Walker`] has.
pub trait Moves {
    /// Whether one of them holds the body up now: it does not fall, jump or need rescuing.
    fn carries(&self) -> bool {
        false
    }

    /// The pace to move at instead of walking and running.
    fn gait(&self, _walker: &Walker) -> Option<Gait> {
        None
    }

    /// Most blocks to go up or down instead of those of the body, while [`Moves::carries`] is true.
    fn reach(&self) -> Option<f64> {
        None
    }

    /// Whether a press in the air is one more jump; if not, it is left for a move of the game.
    fn jumps_in_air(&self) -> bool {
        true
    }

    /// The push the body gets in this tick.
    fn lift(&mut self, _walker: &Walker) -> Option<Lift> {
        None
    }

    /// Whether liquids hold the body up when it falls in, which then calls [`Moves::float`] each tick.
    fn floats(&self) -> bool {
        false
    }

    /// One tick of the body in a liquid whose top is at `level`: sets its height and vertical speed.
    fn float(&mut self, _walker: &mut Walker, _level: f64) {}

    /// The body is out of the liquid, or on a climb.
    fn let_go(&mut self) {}

    /// A tick is over.
    fn ticked(&mut self, _walker: &Walker) {}
}

/// No special moves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NoMoves;

impl Moves for NoMoves {}

#[cfg(test)]
#[path = "moves.test.rs"]
mod tests;
