use super::*;
use crate::presentation::{DEPTH_MIN, DEPTH_SPAN};

#[test]
fn the_shader_spells_out_the_same_curve_and_range() {
    assert!(GRADE_DEPTH_GLSL.contains("smoothstep"));
    assert!(GRADE_DEPTH_GLSL.contains(&format!("{DEPTH_MIN:?}")));
    assert!(DEPTH_FRAGMENT.contains(&format!("{DEPTH_SPAN:?}")));
}

#[test]
fn the_shaders_name_nothing_glsl_reserves() {
    for source in [GRADE_DEPTH_GLSL, DEPTH_FRAGMENT] {
        for reserved in [
            "packed",
            "float distance",
            "float sample",
            "input",
            "output",
        ] {
            assert!(!source.contains(reserved), "{reserved} is reserved");
        }
    }
}

#[test]
fn the_sharp_flag_bypasses_the_depth_curve() {
    assert!(DEPTH_FRAGMENT.contains("alpha <= 0.0 || (sharp < 0.5 && alpha < 0.5)"));
    assert!(
        DEPTH_FRAGMENT.contains("vec4(high / 255.0, (code - high * 256.0) / 255.0, 1.0, sharp)")
    );
    assert!(GRADE_DEPTH_GLSL.contains("if (stored.a > 0.5)"));
    assert!(GRADE_DEPTH_GLSL.contains("return 0.0;"));
}
