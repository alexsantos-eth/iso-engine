use super::*;
use crate::sprites::DrawKind;

const VIEW: ProjectionConfig = ProjectionConfig {
    tile_width: 64.0,
    tile_height: 32.0,
    elevation_step: Some(20.0),
    origin_x: 0.0,
    origin_y: 0.0,
};

/// The top, the bottom and the width of a draw of light.
fn box_of(draw: &SpriteDraw) -> (f64, f64, f64) {
    let DrawKind::Glow { quads, .. } = &draw.kind else {
        panic!("not light");
    };
    let points: Vec<_> = quads.iter().flat_map(|quad| quad.corners).collect();
    let most = |of: fn(&(f64, f64)) -> f64| points.iter().map(of).fold(f64::MIN, f64::max);
    let least = |of: fn(&(f64, f64)) -> f64| points.iter().map(of).fold(f64::MAX, f64::min);
    (
        least(|p| p.1),
        most(|p| p.1),
        most(|p| p.0) - least(|p| p.0),
    )
}

#[test]
fn the_crown_is_smaller_and_higher_than_the_body() {
    let mut out = Vec::new();
    let key = DrawKey {
        depth: 0.0,
        layer: 3,
    };
    let tones = (Color::from_hex(0xffd84a), Color::from_hex(0xff8a24));
    let at = AirPoint::default();
    BallStyle::default().push(key, (at, 0.5), tones, VIEW, &mut out);
    assert_eq!(out.len(), 2);
    let (body, crown) = (box_of(&out[0]), box_of(&out[1]));
    assert!(crown.2 < body.2);
    assert!((crown.0 + crown.1) < (body.0 + body.1));
}
