use super::*;

const SHAPES: GlowShapes = GlowShapes::DEFAULT;

/// How far the farthest corner that shines, or any corner, is from the middle.
fn reach(quads: &[GlowQuad], lit: bool) -> f64 {
    quads
        .iter()
        .flat_map(|quad| quad.corners.iter().zip(quad.alphas))
        .filter(|(_, alpha)| !lit || *alpha > 0.0)
        .map(|((x, y), _)| (x - 10.0).hypot(y - 20.0))
        .fold(0.0, f64::max)
}

#[test]
fn a_dot_is_solid_with_a_soft_rim() {
    let dot = SHAPES.dot((10.0, 20.0), (4.0, 4.0));
    assert!((reach(&dot, true) - 4.0).abs() < 1e-9);
    assert!((reach(&dot, false) - 5.0).abs() < 1e-9);
}

#[test]
fn a_bigger_dot_has_more_corners_up_to_a_limit() {
    let corners = |radius: f64| SHAPES.dot((0.0, 0.0), (radius, radius)).len() / 2;
    assert_eq!(corners(0.05), 8);
    assert!(corners(6.0) > 8);
    assert_eq!(corners(900.0), 22);
}

#[test]
fn a_spot_fades_from_the_middle_to_nothing() {
    let spot = SHAPES.spot((10.0, 20.0), (6.0, 6.0), 0.8);
    assert_eq!(spot.len(), 20);
    assert!((reach(&spot, true) - 3.0).abs() < 1e-9);
    assert!((reach(&spot, false) - 6.0).abs() < 1e-9);
    assert_eq!(spot[0].alphas, [0.8, 0.8 * 0.3, 0.8 * 0.3, 0.8]);
}

#[test]
fn a_star_has_four_thin_arms() {
    let star = SHAPES.star((10.0, 20.0), 8.0, 0.0);
    assert_eq!(star.len(), 4);
    let (x, y) = star[0].corners[2];
    assert!((x - 18.0).abs() < 1e-9 && (y - 20.0).abs() < 1e-9);
    assert_eq!(star[0].alphas[2], 0.0);
}

#[test]
fn a_flake_gets_thin_as_it_tumbles() {
    let width = |flip: f64| {
        let [upper, lower] = SHAPES.flake((0.0, 0.0), 10.0, 0.0, flip);
        let ys = |half: &[GlowQuad]| {
            half.iter()
                .flat_map(|quad| quad.corners)
                .map(|(_, y)| y.abs())
                .fold(0.0, f64::max)
        };
        assert!((ys(&upper) - ys(&lower)).abs() < 1e-9);
        ys(&upper)
    };
    assert!(width(0.0) > 2.0 && width(0.0) < 3.0);
    let edge = width(FRAC_PI_2);
    assert!(edge > 0.0 && edge < 0.4);
}

#[test]
fn a_game_cuts_its_own_shapes() {
    let coarse = GlowShapes {
        spot_corners: 5,
        ..GlowShapes::default()
    };
    assert_eq!(coarse.spot((0.0, 0.0), (1.0, 1.0), 1.0).len(), 10);
}
