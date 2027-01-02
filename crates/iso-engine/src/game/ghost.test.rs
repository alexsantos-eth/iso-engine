//! Tests for the values of ghosts. `picture.test.rs` draws them.

use super::*;

#[test]
fn what_does_not_fit_has_other_colours_and_both_let_the_world_be_seen() {
    let style = GhostStyle::default();
    assert_ne!(style.tint, style.taken_tint);
    assert_ne!(style.outline, style.taken_outline);
    assert!(style.tint.a < 1.0 && style.taken_tint.a < 1.0);
}
