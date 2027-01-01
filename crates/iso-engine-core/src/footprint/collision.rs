use super::cells::Footprint;
use crate::grid::WorldCoord;
use crate::projection::GridPoint;

/// How much of its footprint something blocks.
#[derive(Clone, Debug, PartialEq)]
pub enum Collision {
    /// The same square in the middle of every cell, its side as a fraction of the cell.
    Uniform(f64),
    /// A square for each cell, or for each step along the axis.
    PerCell(Vec<f64>),
    /// One square over the middle of the footprint, its side as a fraction of the longer side.
    Whole(f64),
}

/// A side of its cell a collision stretches to, to join what is beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CollisionArm {
    /// Towards `+x`.
    Px,
    /// Towards `-x`.
    Mx,
    /// Towards `+y`.
    Py,
    /// Towards `-y`.
    My,
}

impl CollisionArm {
    /// The way it goes from the middle of the cell.
    pub const fn step(self) -> (f64, f64) {
        match self {
            Self::Px => (1.0, 0.0),
            Self::Mx => (-1.0, 0.0),
            Self::Py => (0.0, 1.0),
            Self::My => (0.0, -1.0),
        }
    }
}

/// A square that blocks the way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CollisionSquare {
    /// Its middle, in columns.
    pub centre: GridPoint,
    /// Its side, in columns.
    pub side: f64,
}

impl Collision {
    /// Side of the square that blocks the cell at `offset` from the anchor; `0` outside the footprint.
    pub fn side_at(&self, footprint: Footprint, offset: (i32, i32)) -> f64 {
        let Some((along, across)) = footprint.slot_at(offset) else {
            return 0.0;
        };
        match self {
            Self::Uniform(side) => *side,
            Self::Whole(share) => {
                let (nx, ny) = footprint.size();
                share * f64::from(nx.max(ny))
            }
            Self::PerCell(sides) => sides
                .get(footprint.entry_of(sides.len(), along, across))
                .copied()
                .unwrap_or(1.0),
        }
    }

    /// The middle of the square that blocks `cell`, when it is not the middle of the cell.
    pub fn centre_at(
        &self,
        footprint: Footprint,
        anchor: WorldCoord,
        cell: WorldCoord,
    ) -> Option<GridPoint> {
        let Self::Whole(_) = self else {
            return None;
        };
        footprint.slot_at((cell.x - anchor.x, cell.y - anchor.y))?;
        let (nx, ny) = footprint.size();
        Some(GridPoint {
            x: f64::from(anchor.x) + f64::from(nx - 1) / 2.0,
            y: f64::from(anchor.y) + f64::from(ny - 1) / 2.0,
        })
    }

    /// The squares that block `cell`: its own, and one more for each of `arms`.
    pub fn squares_at(
        &self,
        footprint: Footprint,
        anchor: WorldCoord,
        cell: WorldCoord,
        arms: &[CollisionArm],
    ) -> Vec<CollisionSquare> {
        let side = self.side_at(footprint, (cell.x - anchor.x, cell.y - anchor.y));
        let middle = GridPoint {
            x: f64::from(cell.x),
            y: f64::from(cell.y),
        };
        let own = CollisionSquare {
            centre: self.centre_at(footprint, anchor, cell).unwrap_or(middle),
            side,
        };
        let reach = 0.5 - side / 2.0;
        let arms = arms.iter().map(|arm| {
            let (dx, dy) = arm.step();
            CollisionSquare {
                centre: GridPoint {
                    x: middle.x + dx * reach,
                    y: middle.y + dy * reach,
                },
                side,
            }
        });
        std::iter::once(own)
            .chain(arms.filter(|_| side > 0.0))
            .collect()
    }
}

#[cfg(test)]
#[path = "collision.test.rs"]
mod tests;
