use std::ops::RangeInclusive;

use crate::grid::WorldCoord;
use crate::projection::{ProjectionConfig, ScreenPoint, unproject_screen_delta};

/// The cell whose top is under `point`, if its level, which `level_at` tells, is one of `levels`.
pub fn pick_column(
    point: ScreenPoint,
    projection: ProjectionConfig,
    levels: RangeInclusive<i32>,
    level_at: impl Fn(WorldCoord) -> Option<i32>,
) -> Option<WorldCoord> {
    let step = projection
        .elevation_step
        .unwrap_or(projection.tile_height / 2.0);
    levels.rev().find_map(|level| {
        let delta = ScreenPoint {
            x: point.x - projection.origin_x,
            y: point.y - projection.origin_y + f64::from(level) * step,
        };
        let on = unproject_screen_delta(delta, projection);
        let cell = WorldCoord {
            x: on.x.floor() as i32,
            y: on.y.floor() as i32,
        };
        (level_at(cell) == Some(level)).then_some(cell)
    })
}

#[cfg(test)]
#[path = "picking.test.rs"]
mod tests;
