//! Tests for the values of the plain look. `map.test.rs` draws it.

use super::*;

#[test]
fn everything_fits_inside_the_ring() {
    let style = MinimapStyle::default();
    for share in [style.land_share, style.mark_share, style.pin_share] {
        assert!(share > 0.0 && share < 1.0);
    }
}
