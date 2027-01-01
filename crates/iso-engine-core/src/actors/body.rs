use super::config::BodyConfig;
use super::ground::{Ground, Obstacle, column_of, is_liquid, is_stairs, stairs_up};
use crate::grid::{WorldCoord, WorldRect};
use crate::projection::GridPoint;
use crate::terrain::{Material, TerrainColumn};

/// Slack, in blocks, when a level is compared with another.
pub(super) const LEVEL_SLACK: f64 = 1e-9;

/// Slack, in columns, when two overlaps are compared.
const OVERLAP_SLACK: f64 = 1e-9;

/// Why a body could not go where it was asked to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockReason {
    /// The ground is too high, too low or not there.
    Terrain,
    /// Something stands in the way.
    Obstacle,
    /// It is busy on a climb.
    Climbing,
    /// Something is over its head.
    Ceiling,
    /// It is in the air with no jumps left.
    Airborne,
}

/// A move being tried.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stride {
    /// Where the body would be.
    pub to: GridPoint,
    /// Where it is, so that it can always leave what it already overlaps.
    pub from: Option<GridPoint>,
    /// Level of the ground it stands on.
    pub elevation: f64,
    /// Level of its feet.
    pub feet: f64,
    /// Whether it is off the ground.
    pub airborne: bool,
    /// Most blocks it goes up or down.
    pub reach: f64,
}

/// Every cell of `cells`, one column of the map after another.
pub(super) fn each(cells: WorldRect) -> impl Iterator<Item = (i32, i32)> {
    (cells.min_x..=cells.max_x).flat_map(move |x| (cells.min_y..=cells.max_y).map(move |y| (x, y)))
}

impl BodyConfig {
    /// The cells the body touches at `point`.
    pub fn cells(&self, point: GridPoint) -> WorldRect {
        let corner = |offset: f64| {
            column_of(GridPoint {
                x: point.x + offset,
                y: point.y + offset,
            })
        };
        let (min, max) = (corner(-self.radius), corner(self.radius));
        WorldRect {
            min_x: min.x,
            min_y: min.y,
            max_x: max.x,
            max_y: max.y,
        }
    }

    /// Overlap, along an axis, of a body at `at` with a square of `side` centred on `centre`.
    pub(super) fn overlap(&self, at: f64, centre: f64, side: f64) -> f64 {
        let overlap = (at + self.radius).min(centre + side / 2.0)
            - (at - self.radius).max(centre - side / 2.0);
        overlap.max(0.0)
    }

    /// Whether going from `from` to `to` takes the body further into the cell `cell`.
    fn goes_into(&self, cell: WorldCoord, from: GridPoint, to: GridPoint) -> bool {
        let (x, y) = (f64::from(cell.x), f64::from(cell.y));
        self.overlap(to.x, x, 1.0) > self.overlap(from.x, x, 1.0) + OVERLAP_SLACK
            || self.overlap(to.y, y, 1.0) > self.overlap(from.y, y, 1.0) + OVERLAP_SLACK
    }

    /// Whether `obstacle` is high enough over `column` to stand under it.
    fn clears<M: Material>(&self, obstacle: &Obstacle, column: &TerrainColumn<M>) -> bool {
        obstacle
            .elevation
            .is_some_and(|base| base >= f64::from(column.elevation) + self.height - LEVEL_SLACK)
    }

    /// Whether the body gets onto `column` from the level `from`, going up or down `reach` at most.
    fn reaches<M: Material>(&self, column: &TerrainColumn<M>, from: f64, reach: f64) -> bool {
        let rise = f64::from(column.elevation) - from;
        rise.abs() <= reach && (self.climbs_ledges || rise <= self.step_height || is_stairs(column))
    }

    /// Whether the body can stand in the middle of column `(x, y)`, coming from the level `from`.
    pub fn can_stand_on<M: Material>(
        &self,
        ground: &(impl Ground<M> + ?Sized),
        x: i32,
        y: i32,
        from: f64,
    ) -> bool {
        let Some(column) = ground.column_at(x, y) else {
            return false;
        };
        if is_liquid(&column) || !self.reaches(&column, from, self.max_climb) {
            return false;
        }
        ground.obstacles_at(x, y).iter().all(|obstacle| {
            let side = obstacle.blocked_side();
            let centre = obstacle.centre_on(x, y);
            side <= 0.0
                || self.overlap(f64::from(x), centre.x, side) <= 0.0
                || self.overlap(f64::from(y), centre.y, side) <= 0.0
                || self.clears(obstacle, &column)
        })
    }

    /// The column that holds the body up at `point`, or `None` over a liquid or where something takes the spot.
    pub fn support_at<M: Material>(
        &self,
        ground: &(impl Ground<M> + ?Sized),
        point: GridPoint,
    ) -> Option<TerrainColumn<M>> {
        let WorldCoord { x, y } = column_of(point);
        let column = ground.column_at(x, y).filter(|column| !is_liquid(column))?;
        let taken = ground.obstacles_at(x, y).iter().any(|obstacle| {
            let side = obstacle.blocked_side();
            let centre = obstacle.centre_on(x, y);
            side > 0.0
                && !self.clears(obstacle, &column)
                && (point.x - centre.x).abs() < self.radius + side / 2.0
                && (point.y - centre.y).abs() < self.radius + side / 2.0
        });
        (!taken).then_some(column)
    }

    /// What stops `stride`, or `None` when the body fits where it goes.
    pub fn block_reason<M: Material>(
        &self,
        ground: &(impl Ground<M> + ?Sized),
        stride: &Stride,
    ) -> Option<BlockReason> {
        for (x, y) in each(self.cells(stride.to)) {
            let column = ground.column_at(x, y);
            if column.is_none() && !ground.is_made(WorldCoord { x, y }) {
                return Some(BlockReason::Terrain);
            }
            let open = if stride.airborne {
                column.is_none_or(|column| {
                    is_liquid(&column) || stride.feet >= f64::from(column.elevation) - LEVEL_SLACK
                })
            } else {
                column.is_some_and(|column| {
                    if is_liquid(&column) {
                        self.wades
                    } else {
                        self.reaches(&column, stride.elevation, stride.reach)
                    }
                })
            };
            if !open {
                return Some(BlockReason::Terrain);
            }
            if ground
                .obstacles_at(x, y)
                .iter()
                .any(|obstacle| self.stops(obstacle, (x, y), column.as_ref(), stride))
            {
                return Some(BlockReason::Obstacle);
            }
        }
        None
    }

    /// Whether the body fits where `stride` takes it.
    pub fn fits<M: Material>(&self, ground: &(impl Ground<M> + ?Sized), stride: &Stride) -> bool {
        self.block_reason(ground, stride).is_none()
    }

    /// Whether `obstacle`, found on cell `at`, stops `stride`.
    pub(super) fn stops<M: Material>(
        &self,
        obstacle: &Obstacle,
        at: (i32, i32),
        column: Option<&TerrainColumn<M>>,
        stride: &Stride,
    ) -> bool {
        let side = obstacle.blocked_side();
        if side <= 0.0 {
            return false;
        }
        let centre = obstacle.centre_on(at.0, at.1);
        let overlap = |point: GridPoint| {
            (
                self.overlap(point.x, centre.x, side),
                self.overlap(point.y, centre.y, side),
            )
        };
        let to = overlap(stride.to);
        if to.0 <= 0.0 || to.1 <= 0.0 {
            return false;
        }
        if let Some(from) = stride.from.map(overlap)
            && to.0 <= from.0 + OVERLAP_SLACK
            && to.1 <= from.1 + OVERLAP_SLACK
        {
            return false;
        }
        if !stride.airborne {
            return column.is_some_and(|column| !self.clears(obstacle, column));
        }
        let base = obstacle
            .elevation
            .unwrap_or(column.map_or(0.0, |column| f64::from(column.elevation)));
        let height = obstacle.height.unwrap_or(f64::INFINITY);
        stride.feet < base + height - LEVEL_SLACK && stride.feet + self.height > base + LEVEL_SLACK
    }

    /// Whether the body walks off an edge on `stride`, into nothing or a liquid, and not against something.
    pub(super) fn leaves_edge<M: Material>(
        &self,
        ground: &(impl Ground<M> + ?Sized),
        stride: &Stride,
    ) -> bool {
        let open = each(self.cells(stride.to)).any(|(x, y)| match ground.column_at(x, y) {
            Some(column) => is_liquid(&column) && self.wades,
            None => true,
        });
        open && self.fits(
            ground,
            &Stride {
                elevation: 0.0,
                airborne: true,
                ..*stride
            },
        )
    }

    /// Whether stairs let a body with its feet at `feet` go from `from` to `to`: in by their ends, never by a side.
    pub(super) fn respects_stairs<M: Material>(
        &self,
        ground: &(impl Ground<M> + ?Sized),
        from: GridPoint,
        to: GridPoint,
        feet: f64,
    ) -> bool {
        let standing = column_of(from);
        each(self.cells(to)).all(|(x, y)| {
            let cell = WorldCoord { x, y };
            if cell == standing {
                return true;
            }
            let Some((column, up)) = ground.column_at(x, y).zip(stairs_up(ground, cell)) else {
                return true;
            };
            let beside = |side: i32| WorldCoord {
                x: x + up.x * side,
                y: y + up.y * side,
            };
            let level_with_top = f64::from(column.elevation) - feet <= self.step_height;
            standing == beside(-1)
                || (level_with_top && standing == beside(1))
                || !self.goes_into(cell, from, to)
        })
    }

    /// The furthest point from `near` towards `far` where the body fits, both on the level `elevation`.
    pub(super) fn farthest_clear<M: Material>(
        &self,
        ground: &(impl Ground<M> + ?Sized),
        near: GridPoint,
        far: GridPoint,
        elevation: f64,
        reach: f64,
    ) -> GridPoint {
        let fits = |to: GridPoint| {
            self.fits(
                ground,
                &Stride {
                    to,
                    from: None,
                    elevation,
                    feet: 0.0,
                    airborne: false,
                    reach,
                },
            )
        };
        if !fits(near) {
            return near;
        }
        let (mut best, mut blocked) = (near, far);
        for _ in 0..16 {
            let mid = GridPoint {
                x: (best.x + blocked.x) / 2.0,
                y: (best.y + blocked.y) / 2.0,
            };
            if fits(mid) {
                best = mid;
            } else {
                blocked = mid;
            }
        }
        best
    }

    /// The lowest base over the body that its head passes going from the level `head` up to `next`.
    pub(super) fn ceiling<M: Material>(
        &self,
        ground: &(impl Ground<M> + ?Sized),
        point: GridPoint,
        head: f64,
        next: f64,
    ) -> Option<f64> {
        let mut ceiling: Option<f64> = None;
        for (x, y) in each(self.cells(point)) {
            let level = ground
                .column_at(x, y)
                .map_or(0.0, |column| f64::from(column.elevation));
            for obstacle in ground.obstacles_at(x, y) {
                let side = obstacle.blocked_side();
                let reach = self.radius + side / 2.0;
                if side <= 0.0
                    || (point.x - f64::from(x)).abs() >= reach
                    || (point.y - f64::from(y)).abs() >= reach
                {
                    continue;
                }
                let base = obstacle.elevation.unwrap_or(level);
                if head <= base + LEVEL_SLACK
                    && next > base + LEVEL_SLACK
                    && ceiling.is_none_or(|lowest| base < lowest)
                {
                    ceiling = Some(base);
                }
            }
        }
        ceiling
    }
}

#[cfg(test)]
#[path = "body.test.rs"]
mod tests;
