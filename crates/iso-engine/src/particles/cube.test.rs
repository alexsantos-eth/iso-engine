use super::*;
use crate::sprites::DrawKind;

#[test]
fn a_cube_rests_on_its_point() {
    let view = ProjectionConfig {
        tile_width: 64.0,
        tile_height: 32.0,
        elevation_step: Some(20.0),
        origin_x: 100.0,
        origin_y: 100.0,
    };
    let key = DrawKey {
        depth: 2.0,
        layer: 3,
    };
    let at = AirPoint {
        height: 1.0,
        ..AirPoint::default()
    };
    let tones = [0xffffff, 0xcccccc, 0x999999].map(Color::from_hex);
    let draw = cube_draw(key, (at, 0.5), tones, view);
    assert_eq!(draw.key, key);
    let DrawKind::Voxel { faces, .. } = draw.kind else {
        panic!("not a cube");
    };
    let origin = voxel_faces(0.5, 64.0, 32.0, 20.0);
    assert_eq!(faces, moved_faces(origin, (100.0, 80.0)));
    assert_eq!(
        faces.top[0],
        (origin.top[0].0 + 100.0, origin.top[0].1 + 80.0)
    );
}
