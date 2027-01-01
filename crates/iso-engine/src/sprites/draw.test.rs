use super::*;
use iso_engine_core::scene_order::scene_key;

fn test_frame() -> SpriteFrame {
    SpriteFrame {
        x: 0,
        y: 0,
        width: 8,
        height: 8,
    }
}

fn test_layout() -> SpriteLayout {
    SpriteLayout {
        x: 0.0,
        y: 0.0,
        width: 8.0,
        height: 8.0,
    }
}

fn plain_key() -> DrawKey {
    DrawKey {
        depth: 10.0,
        layer: 2,
    }
}

const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (8.0, 0.0), (8.0, 8.0), (0.0, 8.0)];

#[test]
fn a_sprite_is_queued_opaque_and_thins_out_when_made_see_through() {
    let key = scene_key(1.5, 1.5, 0.0, 2, 140.0);
    let whole = SpriteDraw::whole(key, 0, test_frame(), test_layout());
    assert!(matches!(whole.kind, DrawKind::Sprite { opacity, .. } if opacity == 1.0));

    let thinned = whole.see_through(0.4);
    assert!(matches!(thinned.kind, DrawKind::Sprite { opacity, .. } if opacity == 0.4));

    let shade = Rc::new(ShadeLattice::from_coverage(1, 1, vec![0.0; 4]));
    let shaded = SpriteDraw::shaded(key, 0, test_frame(), test_layout(), shade).see_through(0.7);
    assert!(matches!(shaded.kind, DrawKind::Shaded { opacity, .. } if opacity == 0.7));
}

#[test]
fn only_sprites_thin_out() {
    let key = scene_key(1.5, 1.5, 0.0, 2, 140.0);
    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let shadow = SpriteDraw::ground_shadow(key, corners, [(0.0, 0.0); 4], 0.5).see_through(0.4);

    assert!(matches!(shadow.kind, DrawKind::GroundShadow { opacity, .. } if opacity == 0.5));
}

#[test]
fn a_coat_tints_a_whole_sprite_lit_or_shaded_and_nothing_else() {
    let key = scene_key(0.0, 0.0, 0.0, 0, 16.0);
    let coat = Color::new(0.8, 0.7, 0.6, 1.0);
    let whole = SpriteDraw::whole(key, 0, test_frame(), test_layout()).tinted_by(coat);
    assert!(matches!(whole.kind, DrawKind::Sprite { tint, .. } if tint == coat));

    let shade = Rc::new(ShadeLattice::from_coverage(1, 1, vec![0.0; 4]));
    let plain = SpriteDraw::shaded(key, 0, test_frame(), test_layout(), shade.clone());
    assert!(matches!(plain.kind, DrawKind::Shaded { tint, .. } if tint == WHITE));
    let shaded = plain.tinted_by(coat);
    assert!(matches!(shaded.kind, DrawKind::Shaded { tint, .. } if tint == coat));

    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let shadow = SpriteDraw::ground_shadow(key, corners, [(0.0, 0.0); 4], 0.5).tinted_by(coat);
    assert!(matches!(shadow.kind, DrawKind::GroundShadow { .. }));
}

#[test]
fn a_leaning_band_keeps_its_corners_and_its_key() {
    let draw = SpriteDraw::leaning(plain_key(), 0, test_frame(), SQUARE, None);
    assert_eq!(draw.key, plain_key());
    assert_eq!(draw.focus, Focus::Standing);
    let DrawKind::Leaning { corners, shade, .. } = draw.kind else {
        panic!("not a leaning draw");
    };
    assert_eq!(corners, SQUARE);
    assert!(shade.is_none());
}

#[test]
fn a_face_shadow_keeps_its_opacity() {
    let shade = Rc::new(ShadeLattice::from_coverage(1, 1, vec![0.0; 4]));
    let draw = SpriteDraw::face_shadow(plain_key(), SQUARE, shade, 0.4);
    let DrawKind::FaceShadow {
        opacity, corners, ..
    } = draw.kind
    else {
        panic!("not a face shadow");
    };
    assert_eq!((opacity, corners), (0.4, SQUARE));
}

#[test]
fn a_silhouette_carries_its_points_uvs_and_alphas() {
    let corners = (
        vec![(0.0, 0.0), (1.0, 0.0)],
        vec![(0.0, 0.0), (1.0, 1.0)],
        vec![0.5, 1.0],
    );
    let draw = SpriteDraw::silhouette(plain_key(), 0, test_frame(), corners);
    let DrawKind::Silhouette {
        points, uv, alphas, ..
    } = draw.kind
    else {
        panic!("not a silhouette");
    };
    assert_eq!((points.len(), uv.len(), alphas), (2, 2, vec![0.5, 1.0]));
}

#[test]
fn a_ground_ellipse_keeps_its_shape_and_clip() {
    let draw = SpriteDraw::ground_ellipse(
        plain_key(),
        ScreenPoint { x: 3.0, y: 4.0 },
        20.0,
        10.0,
        0.3,
        [[1.0, 0.0], [0.0, 1.0]],
        vec![SQUARE],
    );
    let DrawKind::GroundEllipse {
        width,
        height,
        alpha,
        clip,
        ..
    } = draw.kind
    else {
        panic!("not an ellipse");
    };
    assert_eq!((width, height, alpha, clip.len()), (20.0, 10.0, 0.3, 1));
}

#[test]
fn a_reflection_fades_and_any_other_draw_is_left_alone() {
    let mut reflection = SpriteDraw::reflection(
        plain_key(),
        0,
        test_frame(),
        vec![(0.0, 0.0)],
        vec![(0.0, 0.0)],
        Color::new(1.0, 1.0, 1.0, 0.8),
    );
    reflection.fade_reflection(0.5);
    let DrawKind::Reflection { colour, .. } = reflection.kind else {
        panic!("not a reflection");
    };
    assert!((colour.a - 0.4).abs() < 1e-6);
    let mut whole = SpriteDraw::whole(plain_key(), 0, test_frame(), test_layout());
    whole.fade_reflection(0.5);
    assert!(matches!(whole.kind, DrawKind::Sprite { .. }));
}

#[test]
fn a_shaded_band_is_cut_to_its_band() {
    let layout = test_layout();
    let band = iso_engine_core::assets::footprint_band(
        layout,
        ScreenPoint { x: 4.0, y: 8.0 },
        (4.0, 2.0),
        0,
        2,
        0.0,
    )
    .expect("a two-cell band");
    let shade = Rc::new(ShadeLattice::from_coverage(1, 1, vec![0.0; 4]));
    let draw = SpriteDraw::shaded_band(plain_key(), 0, test_frame(), layout, shade, band);
    assert!(matches!(draw.kind, DrawKind::Shaded { band: Some(_), .. }));
}
