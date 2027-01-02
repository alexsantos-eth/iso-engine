use super::{Exit, Leaving, PlacingConfig};
use crate::grid::WorldCoord;
use crate::projection::GridPoint;

/// What to do after a moment with something to build in hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlacingStep {
    /// Nothing: the player is choosing where, or walking off it on their own.
    Waits,
    /// Walk the player this way, one column long.
    Walks(GridPoint),
    /// Put it up now, and then say so with [`Placing::raised`].
    Raises,
    /// The player could not get out, so it is not built.
    Stuck,
}

/// The player while something is in hand to be built.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacingPlayer {
    /// Where they are.
    pub at: GridPoint,
    /// Whether they are walking on their own.
    pub steers: bool,
    /// Whether the button that builds is held.
    pub holds: bool,
}

/// Something in hand to be built. It goes where the player stands, and up once they are off it.
#[derive(Clone, Debug, PartialEq)]
pub struct Placing<P> {
    /// What it is, in the words of the game.
    pub plan: P,
    /// The cells it takes along `x` and `y`.
    pub size: (i32, i32),
    /// Whether the player may stay on it, as on the ground of a road.
    pub is_flat: bool,
    /// Its lowest corner.
    pub cell: WorldCoord,
    /// Whether it can go up there.
    pub fits: bool,
    /// The player getting off it, once they said yes.
    pub leaving: Option<Leaving>,
    /// Whether another one goes up after this as the player walks with the button held.
    pub laying: bool,
}

impl<P> Placing<P> {
    /// Puts `plan` in hand, under a player at `at`.
    pub fn new(
        config: &PlacingConfig,
        plan: P,
        (size, is_flat): ((i32, i32), bool),
        at: GridPoint,
        can_go: impl Fn(&P, WorldCoord) -> bool,
    ) -> Self {
        let cell = config.anchor_under(at, size, None);
        Self {
            fits: can_go(&plan, cell),
            plan,
            size,
            is_flat,
            cell,
            leaving: None,
            laying: false,
        }
    }

    /// Lets `elapsed_ms` go by, every frame. `can_go` says whether a plan can go up on a cell.
    pub fn follow(
        &mut self,
        config: &PlacingConfig,
        player: PlacingPlayer,
        elapsed_ms: f64,
        can_go: impl Fn(&P, WorldCoord) -> bool,
    ) -> PlacingStep {
        let lays = self.laying && player.holds;
        self.leaving = self.leaving.filter(|one| lays || one.to.is_some());
        if let Some(leaving) = &mut self.leaving {
            let walker = (player.at, player.steers);
            let exit = leaving.advance(config, walker, (self.cell, self.size), elapsed_ms);
            return match exit {
                Exit::Clear => PlacingStep::Raises,
                Exit::Walks(way) => way.map_or(PlacingStep::Waits, PlacingStep::Walks),
                Exit::Stuck => {
                    self.leaving = None;
                    PlacingStep::Stuck
                }
            };
        }
        self.laying = lays;
        let held = (!lays).then_some(self.cell);
        self.cell = config.anchor_under(player.at, self.size, held);
        self.fits = can_go(&self.plan, self.cell);
        if !(lays && self.fits) {
            return PlacingStep::Waits;
        }
        if self.is_flat {
            return PlacingStep::Raises;
        }
        self.leaving = Some(Leaving {
            to: None,
            left_ms: config.leave_ms,
        });
        PlacingStep::Waits
    }

    /// The player says yes. `climb` gives the blocks up to a cell they can walk to. `Stuck` if it cannot be built.
    pub fn confirm(
        &mut self,
        config: &PlacingConfig,
        at: GridPoint,
        climb: impl Fn(WorldCoord) -> Option<i32>,
    ) -> PlacingStep {
        if self.leaving.is_some() {
            return PlacingStep::Waits;
        }
        if !self.fits {
            return PlacingStep::Stuck;
        }
        if self.is_flat {
            return PlacingStep::Raises;
        }
        let Some(to) = config.way_out(at, self.cell, self.size, climb) else {
            return PlacingStep::Stuck;
        };
        self.leaving = Some(Leaving {
            to: Some(to),
            left_ms: config.leave_ms,
        });
        PlacingStep::Waits
    }

    /// It is up, and another one is in hand. With `in_line`, it goes up as soon as the player walks on.
    pub fn raised(&mut self, in_line: bool) {
        self.leaving = None;
        self.fits = false;
        self.laying = in_line;
    }
}

#[cfg(test)]
#[path = "placing.test.rs"]
mod tests;
