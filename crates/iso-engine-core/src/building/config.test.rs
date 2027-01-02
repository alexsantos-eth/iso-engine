//! Tests for where something goes up under the player and how they get out.

use super::*;

const PLACING: PlacingConfig = PlacingConfig::DEFAULT;
const SIZES: [(i32, i32); 4] = [(1, 1), (2, 1), (2, 2), (3, 5)];

const fn cell(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

const fn point(x: f64, y: f64) -> GridPoint {
    GridPoint { x, y }
}

#[test]
fn the_player_is_in_its_middle() {
    for size in SIZES {
        let at = PLACING.anchor_under(point(10.0, 20.0), size, None);
        let middle = |first: i32, size: i32| f64::from(first) + f64::from(size - 1) / 2.0;
        assert!((middle(at.x, size.0) - 10.0).abs() <= 0.5, "{size:?}");
        assert!((middle(at.y, size.1) - 20.0).abs() <= 0.5, "{size:?}");
        assert!(!PLACING.is_off(point(10.0, 20.0), at, size));
    }
}

#[test]
fn it_moves_on_only_when_the_player_is_well_off_its_cell() {
    let mut held = cell(10, 10);
    for (x, expected) in [
        (10.5, 10),
        (10.69, 10),
        (10.71, 11),
        (10.5, 11),
        (10.31, 11),
    ] {
        held = PLACING.anchor_under(point(x, 10.0), (1, 1), Some(held));
        assert_eq!(held, cell(expected, 10), "{x}");
    }
    let nervous = PlacingConfig {
        holds: 0.0,
        ..PLACING
    };
    let at = nervous.anchor_under(point(10.6, 10.0), (1, 1), Some(cell(10, 10)));
    assert_eq!(at, cell(11, 10));
}

#[test]
fn a_player_is_off_when_their_body_is() {
    assert!(!PLACING.is_off(point(10.6, 10.0), cell(10, 10), (1, 1)));
    assert!(PLACING.is_off(point(10.7, 10.0), cell(10, 10), (1, 1)));
    let wide = PlacingConfig {
        body_radius: 0.4,
        ..PLACING
    };
    assert!(!wide.is_off(point(10.7, 10.0), cell(10, 10), (1, 1)));
}

#[test]
fn walking_to_the_way_out_leaves_all_its_cells_free() {
    for size in SIZES {
        let from = point(10.2, 9.9);
        let at = PLACING.anchor_under(from, size, None);
        let out = PLACING.way_out(from, at, size, |_| Some(0)).unwrap();
        assert!(PLACING.is_off(point(f64::from(out.x), f64::from(out.y)), at, size));
    }
}

#[test]
fn the_way_out_is_near_flat_and_towards_the_viewer() {
    let (from, at) = (point(10.0, 10.0), cell(10, 10));
    let out = |climb: &dyn Fn(WorldCoord) -> Option<i32>| PLACING.way_out(from, at, (1, 1), climb);
    let sum = |to: WorldCoord| to.x + to.y;
    assert_eq!(out(&|_| Some(0)).map(sum), Some(19), "nearer to the viewer");
    assert_eq!(out(&|to| (to.x > 10).then_some(0)), Some(cell(11, 10)));
    let climbs_near = |to: WorldCoord| Some(i32::from(sum(to) < 20));
    assert_eq!(out(&climbs_near).map(sum), Some(21), "rather than climbing");
    assert_eq!(out(&|_| None), None);
}
