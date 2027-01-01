use iso_engine_core::water::WAKE_POINTS;

use super::*;
use crate::scene::{ShadingConfig, WaterLook};

#[test]
fn the_two_stages_agree_on_what_they_pass_between_them() {
    assert!(VERTEX.contains("varying vec4 data;"));
    assert!(VERTEX.contains("attribute vec4 normal;"));
    assert!(fragment(&SceneConfig::DEFAULT).contains("varying vec4 data;"));
}

#[test]
fn the_wake_has_as_many_points_as_the_shader_reads() {
    assert!(INPUTS.contains(&format!("uniform vec4 Wake[{WAKE_POINTS}];")));
    assert!(BODY.contains(&format!("i < {};", WAKE_POINTS - 1)));
}

#[test]
fn pixels_are_dropped_by_their_place_on_the_screen() {
    assert!(BODY.contains("bayer4(gl_FragCoord.xy) < data.w"));
}

#[test]
fn the_values_of_the_game_reach_the_shader() {
    let look = SceneConfig {
        light: ShadingConfig {
            ambient: 0.5,
            ..ShadingConfig::DEFAULT
        },
        water: WaterLook {
            deep: [0.0, 0.25, 1.0],
            ..WaterLook::DEFAULT
        },
        ripple: 0.0,
        ..SceneConfig::DEFAULT
    };
    let source = fragment(&look);
    assert!(source.contains("const float AMBIENT = 0.5;"));
    assert!(source.contains("const vec3 DEEP = vec3(0.0, 0.25, 1.0);"));
    assert!(
        source.contains("const float WOBBLE_PX = 0.001;"),
        "never a division by zero"
    );
}
