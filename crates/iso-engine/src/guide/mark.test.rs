//! Tests for where a mark goes.

use super::*;

#[test]
fn a_mark_stays_over_what_is_seen_and_stops_at_the_edge_on_the_way() {
    let room = Rect::new(40.0, 100.0, 300.0, 600.0);
    assert_eq!(edge_point(room, (200.0, 300.0)), (200.0, 300.0));
    let right = edge_point(room, (1190.0, 400.0));
    assert!((right.0 - 340.0).abs() < 1e-3 && (right.1 - 400.0).abs() < 1e-3);
    let above = edge_point(room, (190.0, -900.0));
    assert!((above.0 - 190.0).abs() < 1e-3 && (above.1 - 100.0).abs() < 1e-3);
    let corner = edge_point(room, (-900.0, 2000.0));
    assert!(corner.0 >= 39.9 && corner.1 <= 700.1);
}
