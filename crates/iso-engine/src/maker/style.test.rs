use super::*;

#[test]
fn the_edge_can_be_seen() {
    let style = MakerStyle::default();
    assert!(style.outline.a > 0.0 && style.outline_width > 0.0);
}
