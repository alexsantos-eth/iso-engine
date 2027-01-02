//! Tests for the values of the plain compass. `map.test.rs` draws it.

use super::*;

#[test]
fn the_needle_stays_inside_the_face() {
    let style = CompassStyle::default();
    assert!(style.length_share < 1.0 - 2.0 * style.ring_share);
    assert!(style.width_share < style.length_share);
}
