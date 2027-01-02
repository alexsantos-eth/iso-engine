use crate::actors::BodyConfig;
use crate::grid::WorldCoord;
use crate::projection::GridPoint;

/// How something to build goes along with the player and how they get out of its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacingConfig {
    /// Half the width of the player, in columns.
    pub body_radius: f64,
    /// Columns past the edge of its cell that the player walks before it moves to the next one.
    pub holds: f64,
    /// Columns of detour that a block up or down is worth on the way out.
    pub climb_cost: f64,
    /// Columns that each column towards the viewer shortens a way out, so that what is built hides nobody.
    pub near_viewer: f64,
    /// Milliseconds the player has to get out on their own.
    pub leave_ms: f64,
}

impl PlacingConfig {
    /// For a player as wide as the default body.
    pub const DEFAULT: Self = Self {
        body_radius: BodyConfig::DEFAULT.radius,
        holds: 0.2,
        climb_cost: 2.0,
        near_viewer: 0.15,
        leave_ms: 2500.0,
    };

    /// The anchor of something of `size` with `point` in its middle, or `held` while that one is still good.
    pub fn anchor_under(
        &self,
        point: GridPoint,
        size: (i32, i32),
        held: Option<WorldCoord>,
    ) -> WorldCoord {
        let along = |at: f64, size: i32, held: Option<i32>| {
            let middle = at - f64::from(size - 1) / 2.0;
            held.filter(|held| (middle - f64::from(*held)).abs() <= 0.5 + self.holds)
                .unwrap_or_else(|| middle.round() as i32)
        };
        WorldCoord {
            x: along(point.x, size.0, held.map(|held| held.x)),
            y: along(point.y, size.1, held.map(|held| held.y)),
        }
    }

    /// Whether a player at `point` touches none of the cells of something of `size` anchored on `cell`.
    pub fn is_off(&self, point: GridPoint, cell: WorldCoord, size: (i32, i32)) -> bool {
        let off = |at: f64, first: i32, size: i32| {
            at <= f64::from(first) - 0.5 - self.body_radius
                || at >= f64::from(first + size) - 0.5 + self.body_radius
        };
        off(point.x, cell.x, size.0) || off(point.y, cell.y, size.1)
    }

    /// The best cell beside something of `size` on `cell` to walk out to. `climb` gives the blocks up to it, if any.
    pub fn way_out(
        &self,
        point: GridPoint,
        cell: WorldCoord,
        size: (i32, i32),
        climb: impl Fn(WorldCoord) -> Option<i32>,
    ) -> Option<WorldCoord> {
        let at = |x: i32, y: i32| WorldCoord { x, y };
        let (right, top) = (cell.x + size.0, cell.y + size.1);
        let across = (cell.x..right).flat_map(|x| [at(x, top), at(x, cell.y - 1)]);
        let along = (cell.y..top).flat_map(|y| [at(right, y), at(cell.x - 1, y)]);
        let cost = |to: WorldCoord, climb: i32| {
            let far = (f64::from(to.x) - point.x).hypot(f64::from(to.y) - point.y);
            far + self.climb_cost * f64::from(climb.abs())
                + self.near_viewer * f64::from(to.x + to.y)
        };
        across
            .chain(along)
            .filter_map(|to| climb(to).map(|climb| (cost(to, climb), to)))
            .min_by(|one, other| one.0.total_cmp(&other.0))
            .map(|(_, to)| to)
    }
}

impl Default for PlacingConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;
