use super::*;
use crate::shadows::BakedShadowConfig;

#[test]
fn foam_is_drawn_over_the_shadows_and_these_over_the_blocks() {
    let config = BlockConfig::default();
    assert!(config.layer < BakedShadowConfig::DEFAULT.layer);
    assert!(BakedShadowConfig::DEFAULT.layer < config.foam_layer);
}

#[test]
fn more_corners_cover_more() {
    assert!(BlockConfig::DEFAULT.fringe_cover.is_sorted());
}
