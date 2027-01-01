use super::*;

#[test]
fn the_two_kinds_of_vertex_fall_either_side_of_the_shaders_cut() {
    const { assert!(SPRITE < 0.5) };
    const { assert!(SHADOW > 0.5) };
}

#[test]
fn a_sprite_vertex_carries_no_shadow_coordinate_and_the_sprite_kind() {
    let v = vertex((10.0, 20.0), (0.25, 0.5), WHITE, (0.0, 0.0), SPRITE);

    assert_eq!(v.position, vec3(10.0, 20.0, 0.0));
    assert_eq!(v.uv, vec2(0.25, 0.5));
    assert_eq!(v.color, [255, 255, 255, 255]);
    assert_eq!(v.normal, vec4(0.0, 0.0, SPRITE, 0.0));
}

#[test]
fn a_shadow_vertex_carries_where_to_read_the_map() {
    let v = vertex(
        (1.0, 2.0),
        (0.5, 0.5),
        Color::new(0.0, 0.0, 0.0, 0.5),
        (0.125, 0.75),
        SHADOW,
    );

    assert_eq!(v.normal, vec4(0.125, 0.75, SHADOW, 0.0));
    assert_eq!(v.color[3], 127);
}

#[test]
fn an_opaque_sprite_wears_no_veil() {
    let none = Veil {
        alpha: 1.0,
        dither: 0.0,
    };
    assert_eq!(Veil::of(1.0, true), none);
    assert_eq!(Veil::of(1.0, false), none);
    assert_eq!(Veil::of(f32::NAN, true), none);

    let plain = vertex((1.0, 2.0), (0.5, 0.5), WHITE, (0.0, 0.0), SPRITE);
    let veiled = none.over(plain);
    assert_eq!(veiled.normal, plain.normal);
    assert_eq!(veiled.color, plain.color);
}

#[test]
fn under_the_scene_material_the_veil_drops_pixels_and_keeps_the_rest_solid() {
    let veil = Veil::of(0.25, true);
    assert_eq!(veil.alpha, 1.0);
    assert_eq!(veil.dither, 0.75);

    let v = veil.over(vertex((0.0, 0.0), (0.0, 0.0), WHITE, (0.0, 0.0), SPRITE));
    assert_eq!(v.normal, vec4(0.0, 0.0, SPRITE, 0.75));
    assert_eq!(v.color[3], 255);
}

#[test]
fn without_the_scene_material_the_veil_is_plain_transparency() {
    let veil = Veil::of(0.5, false);
    assert_eq!(veil.dither, 0.0);

    let v = veil.over(vertex((0.0, 0.0), (0.0, 0.0), WHITE, (0.0, 0.0), SPRITE));
    assert_eq!(v.normal.w, 0.0);
    assert_eq!(v.color[3], 128);
}

#[test]
fn the_unlit_flag_falls_above_the_shaders_cut_and_a_sprite_default_below() {
    const { assert!(UNLIT > 0.5) };
    let v = vertex((0.0, 0.0), (0.0, 0.0), WHITE, (0.0, 0.0), SPRITE);
    assert!(v.normal.x < 0.5);
}

#[test]
fn the_blob_flag_is_above_every_other_map_flag() {
    const { assert!(BLOB > 7.5 && WALL_FOAM < 7.5 && TERRAIN < 3.5) };
    const { assert!(BLOB > SHEET_NORMALS && BLOB > UNLIT) };
}

#[test]
fn a_blob_flag_carries_an_eighth_of_its_strength_and_never_reaches_the_next_flag() {
    assert_eq!(blob_flag(0.0), 8.0);
    assert_eq!(blob_flag(4.0), 8.5);
    assert!(blob_flag(100.0) < 9.0);
    assert_eq!(blob_flag(-3.0), 8.0);
}

#[test]
fn a_blobs_weights_keep_normal_z_below_the_shadow_cut() {
    assert_eq!(blob_weights(0.25, 0.0), (0.25, 0.0));
    let (_, z) = blob_weights(0.0, 1.0);
    assert!(z > 0.0 && z < 0.5);
}
