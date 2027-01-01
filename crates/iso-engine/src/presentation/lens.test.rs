use super::*;

const LENS: LensConfig = LensConfig::DEFAULT;

#[test]
fn the_vogel_taps_fill_the_unit_disc_evenly() {
    let taps = vogel_offsets(LENS.taps);
    assert_eq!(taps.len(), LENS.taps);
    for (x, y) in &taps {
        assert!(x.hypot(*y) <= 1.0 + 1e-6);
    }
    let inner = taps
        .iter()
        .filter(|(x, y)| x.hypot(*y) < 0.5_f32.sqrt())
        .count();
    assert_eq!(inner, LENS.taps / 2, "half the taps in half the area");
    let (sx, sy) = taps
        .iter()
        .fold((0.0, 0.0), |(sx, sy), (x, y)| (sx + x, sy + y));
    assert!(sx.abs() / (LENS.taps as f32) < 0.1 && sy.abs() / (LENS.taps as f32) < 0.1);
}

#[test]
fn consecutive_taps_turn_by_the_golden_angle() {
    let taps = vogel_offsets(4);
    let angle = |(x, y): (f32, f32)| y.atan2(x);
    let turn = (angle(taps[2]) - angle(taps[1])).rem_euclid(std::f32::consts::TAU);
    assert!((turn - GOLDEN_ANGLE).abs() < 1e-4, "turn {turn}");
}

#[test]
fn the_shader_carries_the_authored_vignette_and_gain() {
    let glsl = lens_glsl(&LENS);
    assert!(glsl.contains("float vignette("));
    assert!(glsl.contains(&format!(
        "smoothstep({}, 1.0, reach)",
        glsl_float(LENS.vignette_start)
    )));
    assert!(glsl.contains(&glsl_float(LENS.vignette)));
    assert!(glsl.contains(&format!(
        "1.0 + {} + {} * focus",
        glsl_float(LENS.saturation),
        glsl_float(LENS.focus_saturation)
    )));
}

#[test]
fn the_shader_unrolls_every_tap_and_names_its_functions() {
    let glsl = lens_glsl(&LENS);
    assert_eq!(glsl.matches("bokehTap(").count(), LENS.taps + 1);
    for name in ["vec3 bokeh(", "vec3 lensTone(", "float vignette("] {
        assert!(glsl.contains(name), "{name} missing");
    }
    assert!(
        !glsl.contains("microContrast"),
        "the unsharp mask was taken out"
    );
    for reserved in [
        "packed",
        "float distance",
        "float sample",
        "input",
        "output",
    ] {
        assert!(!glsl.contains(reserved), "{reserved} is reserved");
    }
}

#[test]
fn every_number_the_shader_gets_is_a_glsl_float() {
    for value in [0.0f32, 1.0, -0.25, 2.399_963, 1e-7] {
        let literal = glsl_float(value);
        assert!(literal.contains('.') || literal.contains('e'), "{literal}");
        assert!((literal.parse::<f32>().unwrap() - value).abs() < 1e-6);
    }
}

#[test]
fn the_glow_blur_reads_as_many_taps_as_the_scene_blur() {
    let glsl = glow_lens_glsl(&LENS);
    assert_eq!(
        glsl.matches("texture2D(GlowMap, point + ").count(),
        LENS.taps
    );
    assert!(glsl.contains("vec4 glowBokeh(vec2 point, float radius)"));
}

#[test]
fn every_bokeh_tap_is_turned_by_the_pixel_s_own_angle() {
    let lens = lens_glsl(&LENS);
    let glow = glow_lens_glsl(&LENS);
    assert_eq!(lens.matches("turn * vec2(").count(), LENS.taps);
    assert_eq!(glow.matches("turn * vec2(").count(), LENS.taps);
    assert!(BOKEH_TURN_GLSL.contains("mat2 bokehTurn()"));
    assert!(BOKEH_TURN_GLSL.contains("gl_FragCoord"));
}

#[test]
fn a_game_grinds_its_own_lens() {
    let cheap = LensConfig {
        taps: 6,
        vignette: 0.5,
        ..LensConfig::default()
    };
    let glsl = lens_glsl(&cheap);
    assert_eq!(glsl.matches("turn * vec2(").count(), 6);
    assert!(glsl.contains("1.0 - 0.5 * smoothstep(0.55, 1.0, reach)"));
    assert!(glow_lens_glsl(&cheap).contains("return sum / 6.0;"));
    let none = LensConfig { taps: 0, ..cheap };
    assert!(glow_lens_glsl(&none).contains("return sum / 1.0;"));
}

#[test]
fn a_colour_is_a_glsl_vector() {
    assert_eq!(glsl_vec3([1.0, 0.42, 0.0]), "vec3(1.0, 0.42, 0.0)");
}
