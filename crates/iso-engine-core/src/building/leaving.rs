use super::PlacingConfig;
use crate::grid::WorldCoord;
use crate::projection::GridPoint;

/// The player getting off the cells of what they are building.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leaving {
    /// The cell they are taken to, or `None` when they walk on their own, as in a line of things.
    pub to: Option<WorldCoord>,
    /// Milliseconds left to get there.
    pub left_ms: f64,
}

/// How far the player has got.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Exit {
    /// They are off.
    Clear,
    /// They are on their way, in this direction unless they walk on their own.
    Walks(Option<GridPoint>),
    /// They cannot get out.
    Stuck,
}

impl Leaving {
    /// Lets `elapsed_ms` go by for a player at `at`, who walks on their own if `steers`, off `size` cells from `cell`.
    pub fn advance(
        &mut self,
        config: &PlacingConfig,
        (at, steers): (GridPoint, bool),
        (cell, size): (WorldCoord, (i32, i32)),
        elapsed_ms: f64,
    ) -> Exit {
        if config.is_off(at, cell, size) {
            return Exit::Clear;
        }
        let Some(to) = self.to.filter(|_| !steers) else {
            return Exit::Walks(None);
        };
        self.left_ms -= elapsed_ms;
        if self.left_ms <= 0.0 {
            return Exit::Stuck;
        }
        let (dx, dy) = (f64::from(to.x) - at.x, f64::from(to.y) - at.y);
        let far = dx.hypot(dy).max(f64::EPSILON);
        Exit::Walks(Some(GridPoint {
            x: dx / far,
            y: dy / far,
        }))
    }
}

#[cfg(test)]
#[path = "leaving.test.rs"]
mod tests;
