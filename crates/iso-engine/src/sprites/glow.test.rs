use super::*;
use iso_engine_core::assets::{SpriteFrame, SpriteLayout};
use iso_engine_core::scene_order::DrawKey;
use macroquad::prelude::WHITE;

use crate::sprites::ATLAS_TEXTURE;

const LAYER: i32 = 3;

fn test_frame() -> SpriteFrame {
    SpriteFrame {
        x: 0,
        y: 0,
        width: 8,
        height: 8,
    }
}

fn glow_at(key: DrawKey, hidden: bool) -> SpriteDraw {
    let quad = GlowQuad {
        corners: [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)],
        alphas: [0.5; 4],
    };
    let draw = SpriteDraw::glow(key, vec![quad], WHITE);
    if hidden {
        draw.hidden_by_scene(None)
    } else {
        draw
    }
}

fn standing_at(depth: f64, layer: i32, x: f64) -> SpriteDraw {
    let layout = SpriteLayout {
        x,
        y: -5.0,
        width: 6.0,
        height: 30.0,
    };
    SpriteDraw::whole(
        DrawKey { depth, layer },
        ATLAS_TEXTURE,
        test_frame(),
        layout,
    )
}

fn alphas(draw: &SpriteDraw) -> [f32; 4] {
    match &draw.kind {
        DrawKind::Glow { quads, .. } => quads[0].alphas,
        _ => panic!("a glow"),
    }
}

fn solid_in_layout(draw: &SpriteDraw, at: (f64, f64)) -> bool {
    match &draw.kind {
        DrawKind::Sprite { layout, .. } => {
            at.0 >= layout.x
                && at.0 < layout.x + layout.width
                && at.1 >= layout.y
                && at.1 < layout.y + layout.height
        }
        _ => false,
    }
}

/// A round light: twelve slices that fade out from the middle, each of an inner and an outer quad.
fn dot(at: (f64, f64), radius: (f64, f64)) -> Vec<GlowQuad> {
    let point = |step: usize, far: f64| {
        let angle = std::f64::consts::TAU * (step % 12) as f64 / 12.0;
        (
            at.0 + radius.0 * far * angle.cos(),
            at.1 + radius.1 * far * angle.sin(),
        )
    };
    let quad = |step, (from, to), (inner, outer)| GlowQuad {
        corners: [
            point(step, from),
            point(step, to),
            point(step + 1, to),
            point(step + 1, from),
        ],
        alphas: [inner, outer, outer, inner],
    };
    (0..12)
        .flat_map(|step| {
            [
                quad(step, (0.0, 0.5), (1.0, 0.6)),
                quad(step, (0.5, 1.0), (0.6, 0.0)),
            ]
        })
        .collect()
}

#[test]
fn a_glow_loses_the_corners_that_something_in_front_covers() {
    let key = DrawKey {
        depth: 5.0,
        layer: 1,
    };
    let scene = [standing_at(9.0, LAYER, 8.0)];
    let mut glows = [glow_at(key, true)];
    hide_where(&scene, &mut glows, LAYER, solid_in_layout);
    // The covering sprite spans x 8..14: the right-hand corners go dark, the left ones stay.
    assert_eq!(alphas(&glows[0]), [0.5, 0.0, 0.0, 0.5]);
}

#[test]
fn what_sorts_before_the_glow_never_covers_it() {
    let key = DrawKey {
        depth: 5.0,
        layer: 1,
    };
    let scene = [standing_at(2.0, LAYER, 8.0)];
    let mut glows = [glow_at(key, true)];
    hide_where(&scene, &mut glows, LAYER, solid_in_layout);
    assert_eq!(alphas(&glows[0]), [0.5; 4]);
}

#[test]
fn only_marked_glows_and_only_the_entity_layer_count() {
    let key = DrawKey {
        depth: 5.0,
        layer: 1,
    };
    let entity = standing_at(9.0, LAYER, 8.0);
    let terrain = standing_at(9.0, 0, 8.0);
    let mut plain = [glow_at(key, false)];
    hide_where(&[entity], &mut plain, LAYER, solid_in_layout);
    assert_eq!(alphas(&plain[0]), [0.5; 4]);
    let mut marked = [glow_at(key, true)];
    hide_where(&[terrain], &mut marked, LAYER, solid_in_layout);
    assert_eq!(alphas(&marked[0]), [0.5; 4]);
}

#[test]
fn a_point_is_inside_a_convex_polygon_whichever_way_it_winds() {
    let square = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
    let reversed = [(0.0, 0.0), (0.0, 4.0), (4.0, 4.0), (4.0, 0.0)];
    for corners in [square, reversed] {
        assert!(inside_convex(&corners, (2.0, 2.0)));
        assert!(!inside_convex(&corners, (5.0, 2.0)));
    }
}

#[test]
fn the_artwork_a_glow_shines_from_never_hides_it() {
    let key = DrawKey {
        depth: 5.0,
        layer: 3,
    };
    let scene = [standing_at(9.0, LAYER, 8.0)];
    let own = match &scene[0].kind {
        DrawKind::Sprite { frame, .. } => Some(*frame),
        _ => None,
    };
    let mut glows = [glow_at(key, false).hidden_by_scene(own)];
    hide_where(&scene, &mut glows, LAYER, solid_in_layout);
    assert_eq!(alphas(&glows[0]), [0.5; 4]);
}

#[test]
fn a_welded_glow_keeps_its_triangles_with_a_fraction_of_the_corners() {
    let quads = dot((50.0, 40.0), (20.0, 20.0));
    let (mut corners, mut indices) = (Vec::new(), Vec::new());
    weld_glow(&quads, &mut corners, &mut indices);

    assert!(corners.len() * 3 < quads.len() * 4);
    let steps = quads.len() / 2;
    assert_eq!(indices.len(), steps * 9);
    let whole = |quad: &GlowQuad| {
        let at = |n: usize| (quad.corners[n], quad.alphas[n]);
        [[at(0), at(1), at(2)], [at(0), at(2), at(3)]]
    };
    let wanted: Vec<_> = quads
        .iter()
        .flat_map(whole)
        .filter(|[a, b, c]| a != b && b != c && a != c)
        .collect();
    let drawn: Vec<_> = indices
        .chunks(3)
        .map(|t| [t[0], t[1], t[2]].map(|n| corners[usize::from(n)]))
        .collect();
    assert_eq!(drawn, wanted);
}

#[test]
fn a_glow_past_the_edge_of_the_screen_is_not_drawn() {
    let size = (100.0, 80.0);
    let at = |x: f64, y: f64| dot((x, y), (4.0, 4.0));

    assert!(glow_reaches(&at(50.0, 40.0), size));
    assert!(glow_reaches(&at(-3.0, 40.0), size));
    assert!(!glow_reaches(&at(-10.0, 40.0), size));
    assert!(!glow_reaches(&at(50.0, 90.0), size));
}
