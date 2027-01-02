use super::*;
use crate::projection::{GridPoint, project_block};

const VIEW: ProjectionConfig = ProjectionConfig {
    tile_width: 64.0,
    tile_height: 32.0,
    elevation_step: Some(20.0),
    origin_x: 300.0,
    origin_y: 200.0,
};

/// Flat ground, with a tower five blocks high on one cell.
fn level_at(cell: WorldCoord) -> Option<i32> {
    let is_near = cell.x.abs() < 9 && cell.y.abs() < 9;
    is_near.then_some(if (cell.x, cell.y) == (1, 1) { 5 } else { 0 })
}

/// The point of the screen over the middle of a cell, at a level.
fn over(x: i32, y: i32, level: i32, view: ProjectionConfig) -> ScreenPoint {
    let middle = GridPoint {
        x: f64::from(x) + 0.5,
        y: f64::from(y) + 0.5,
    };
    let on = project_block(middle, f64::from(level), view);
    ScreenPoint {
        x: on.screen_x,
        y: on.screen_y,
    }
}

#[test]
fn the_cell_under_a_point_is_found_at_its_own_level() {
    let pick = |point| pick_column(point, VIEW, -3..=8, level_at);
    assert_eq!(pick(over(-4, 2, 0, VIEW)), Some(WorldCoord { x: -4, y: 2 }));
    assert_eq!(pick(over(1, 1, 5, VIEW)), Some(WorldCoord { x: 1, y: 1 }));
}

#[test]
fn a_high_top_covers_what_is_behind_it() {
    let point = over(1, 1, 5, VIEW);
    let ground = pick_column(point, VIEW, 0..=0, level_at);
    assert!(ground.is_some_and(|cell| cell.x > 1 && cell.y > 1));
}

#[test]
fn there_is_nothing_past_the_world() {
    assert_eq!(
        pick_column(over(20, 20, 0, VIEW), VIEW, -3..=8, level_at),
        None
    );
}

#[test]
fn blocks_are_half_a_tile_high_unless_told_otherwise() {
    let view = ProjectionConfig {
        elevation_step: None,
        ..VIEW
    };
    let found = pick_column(over(1, 1, 5, view), view, 1..=8, level_at);
    assert_eq!(found, Some(WorldCoord { x: 1, y: 1 }));
}
