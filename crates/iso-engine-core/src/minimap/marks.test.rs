//! Tests for what gets a sign on the map.

use super::*;

const fn at(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

#[test]
fn a_mark_counts_from_the_middle() {
    let marks = marks_around(at(10, 20), 5, [(at(12, 17), "shop")]);
    let (dx, dy, kind) = (2, -3, "shop");
    assert_eq!(marks, [MapMark { dx, dy, kind }]);
}

#[test]
fn what_is_beyond_the_round_edge_is_left_out() {
    let places = [(at(6, 0), 1), (at(4, 4), 2), (at(5, 0), 3)];
    let marks = marks_around(at(0, 0), 5, places);
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].kind, 3);
}

#[test]
fn its_place_grows_with_the_size_of_the_map() {
    let mark = marks_around(at(0, 0), 5, [(at(3, 0), ())])[0];
    let (right, down) = mark.offset(10.0);
    assert!(right > 0.0 && (right + down).abs() < 1e-4);
    assert!((right.hypot(down) - 30.0).abs() < 1e-3);
}
