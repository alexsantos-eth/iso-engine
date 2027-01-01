use super::creature::Creature;
use super::species::Species;
use crate::grid::WorldCoord;
use crate::projection::GridPoint;

/// Where the body of a creature is and how big it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CreatureBody {
    /// The point its square is centred on: its feet.
    pub centre: GridPoint,
    /// Side of the square, in blocks.
    pub side: f64,
    /// Level of its feet.
    pub elevation: f64,
    /// How tall it is, in blocks.
    pub height: f64,
}

/// A body that creatures make way for, such as the player's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Presser {
    /// Where it is.
    pub at: GridPoint,
    /// Level of its feet.
    pub feet: f64,
    /// Half the side of its square, in columns.
    pub radius: f64,
}

impl<S: Species> Creature<S> {
    /// Its body this tick, scaled by its look.
    pub fn body(&self) -> CreatureBody {
        let pose = self.pose();
        let scale = self.look().scale;
        let (side, height) = self.species.body();
        CreatureBody {
            centre: GridPoint {
                x: pose.x,
                y: pose.y,
            },
            side: side * scale,
            elevation: pose.elevation + pose.height,
            height: height * scale,
        }
    }
}

impl CreatureBody {
    /// Whether its square reaches into `cell`.
    pub fn covers(&self, cell: WorldCoord) -> bool {
        let half = self.side / 2.0;
        let reaches = |centre: f64, at: i32| {
            let at = f64::from(at);
            centre + half > at - 0.5 && centre - half < at + 0.5
        };
        reaches(self.centre.x, cell.x) && reaches(self.centre.y, cell.y)
    }

    /// Whether `presser` touches it: their squares overlap and its feet are not over its back.
    pub fn pressed_by(&self, presser: &Presser) -> bool {
        let reach = presser.radius + self.side / 2.0;
        (presser.at.x - self.centre.x).abs() < reach
            && (presser.at.y - self.centre.y).abs() < reach
            && presser.feet < self.elevation + self.height
    }
}

#[cfg(test)]
#[path = "body.test.rs"]
mod tests;
