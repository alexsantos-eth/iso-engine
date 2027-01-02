//! Tests for directions on the map, which is turned like the world on the screen.

use std::f64::consts::{FRAC_PI_4, PI};

use super::*;
use crate::projection::{ProjectionConfig, project_grid_point};

const HERE: GridPoint = GridPoint { x: 3.0, y: -2.0 };

fn towards(dx: f64, dy: f64) -> Bearing {
    let to = GridPoint {
        x: HERE.x + dx,
        y: HERE.y + dy,
    };
    Bearing::between(HERE, to).unwrap()
}

#[test]
fn x_goes_up_right_and_y_up_left() {
    let (x, y) = map_offset(1.0, 0.0);
    assert!(x > 0.0 && y < 0.0 && (x + y).abs() < 1e-9);
    let (x, y) = map_offset(0.0, 1.0);
    assert!(x < 0.0 && y < 0.0 && (x - y).abs() < 1e-9);
    assert_eq!(map_offset(0.0, 0.0), (0.0, 0.0));
}

#[test]
fn the_map_turns_the_way_the_world_does_on_the_screen() {
    let view = ProjectionConfig {
        tile_width: 64.0,
        tile_height: 32.0,
        elevation_step: None,
        origin_x: 0.0,
        origin_y: 0.0,
    };
    for (x, y) in [(2.0, 1.0), (-1.0, 3.0), (-4.0, -1.0), (1.0, -5.0)] {
        let seen = project_grid_point(GridPoint { x, y }, view);
        let (right, down) = map_offset(x, y);
        assert!(seen.x * right > 0.0 && seen.y * down > 0.0, "({x}, {y})");
    }
}

#[test]
fn a_bearing_is_clockwise_from_the_top() {
    assert!((towards(1.0, 0.0).angle - FRAC_PI_4).abs() < 1e-9);
    assert!((towards(0.0, 1.0).angle + FRAC_PI_4).abs() < 1e-9);
    assert!(towards(2.0, 2.0).angle.abs() < 1e-9);
    assert!((towards(-1.0, -1.0).angle.abs() - PI).abs() < 1e-9);
    assert!((towards(3.0, 4.0).distance - 5.0).abs() < 1e-9);
}

#[test]
fn its_direction_is_that_of_the_map() {
    let (right, down) = towards(3.0, 4.0).direction();
    let (x, y) = map_offset(3.0, 4.0);
    assert!((right - x / 5.0).abs() < 1e-9 && (down - y / 5.0).abs() < 1e-9);
}

#[test]
fn there_is_no_way_to_where_you_are() {
    assert_eq!(Bearing::between(HERE, HERE), None);
}
