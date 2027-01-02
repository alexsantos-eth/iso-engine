use super::*;

#[test]
fn what_is_higher_is_drawn_higher() {
    let view = ProjectionConfig {
        tile_width: 64.0,
        tile_height: 32.0,
        elevation_step: Some(20.0),
        origin_x: 100.0,
        origin_y: 200.0,
    };
    let ground = AirPoint {
        x: 2.0,
        y: 0.0,
        height: 0.0,
    };
    assert_eq!(ground.on_screen(view), (164.0, 168.0));
    let high = ground.moved(0.0, 0.0, 1.5);
    assert_eq!(high.on_screen(view), (164.0, 138.0));
    assert_eq!(
        ground.moved(-2.0, 1.0, 3.0),
        AirPoint {
            x: 0.0,
            y: 1.0,
            height: 3.0
        }
    );
}
