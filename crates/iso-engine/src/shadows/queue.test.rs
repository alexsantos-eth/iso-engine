use super::*;

const PROJECTION: ProjectionConfig = ProjectionConfig {
    tile_width: 64.0,
    tile_height: 32.0,
    elevation_step: Some(20.0),
    origin_x: 100.0,
    origin_y: 100.0,
};

#[test]
fn a_cell_goes_from_its_nearest_corner_around() {
    let [near, right, far, left] = cell_corners(WorldCoord { x: 0, y: 0 }, 1.0, PROJECTION);
    assert_eq!(near, (100.0, 80.0));
    assert_eq!(right, (132.0, 64.0));
    assert_eq!(far, (100.0, 48.0));
    assert_eq!(left, (68.0, 64.0));
}

#[test]
fn only_what_touches_the_screen_is_drawn() {
    let at = |x: i32, y: i32| cell_corners(WorldCoord { x, y }, 0.0, PROJECTION);
    let seen = |x, y| touches(&at(x, y), (200.0, 120.0));
    assert!(seen(0, 0));
    assert!(!seen(4, -4), "right of it");
    assert!(!seen(-4, 4), "left of it");
    assert!(!seen(4, 4), "over it");
    assert!(!seen(-2, -2), "under it");
}
