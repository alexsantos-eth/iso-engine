use super::*;
use crate::blocks::BlockConfig;

const VIEW: ProjectionConfig = ProjectionConfig {
    tile_width: 64.0,
    tile_height: 32.0,
    elevation_step: Some(32.0),
    origin_x: 0.0,
    origin_y: 0.0,
};
const SCREEN: (f64, f64) = (800.0, 600.0);

fn layout(x: f64) -> SpriteLayout {
    SpriteLayout {
        x,
        y: -300.0,
        width: 64.0,
        height: 128.0,
    }
}

#[test]
fn it_goes_between_the_water_and_its_foam() {
    let blocks = BlockConfig::DEFAULT;
    let layer = ReflectionStyle::default().layer;
    assert!(blocks.layer < layer && layer < blocks.foam_layer);
}

#[test]
fn only_what_hangs_into_the_screen_shows() {
    let shows = |layout, feet| ReflectionStyle::DEFAULT.may_show(layout, feet, VIEW, SCREEN);
    assert!(shows(layout(100.0), -10.0), "it hangs down into it");
    assert!(!shows(layout(100.0), -500.0), "too far above");
    assert!(!shows(layout(100.0), 700.0), "under the screen");
    assert!(!shows(layout(900.0), 100.0), "to its right");
    assert!(!shows(layout(-100.0), 100.0), "to its left");
}

#[test]
fn a_longer_reach_shows_what_is_higher() {
    let far = ReflectionStyle {
        reach: 20.0,
        ..ReflectionStyle::DEFAULT
    };
    assert!(far.may_show(layout(100.0), -500.0, VIEW, SCREEN));
}

#[test]
fn a_block_without_a_height_is_half_a_tile() {
    let flat = ProjectionConfig {
        elevation_step: None,
        ..VIEW
    };
    assert_eq!(block_height(flat), 16.0);
    assert_eq!(block_height(VIEW), 32.0);
}
