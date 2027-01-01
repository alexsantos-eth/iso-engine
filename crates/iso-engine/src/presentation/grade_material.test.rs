use super::*;

fn plain(config: &GradeConfig) -> String {
    fragment(config, &ScreenEffect::default())
}

#[test]
fn it_blurs_by_depth_and_through_the_lens() {
    let glsl = plain(&GradeConfig::DEFAULT);
    for part in [
        GRADE_DEPTH_GLSL,
        &lens_glsl(&LensConfig::DEFAULT),
        "float radius = max(blurRadius(seen), MenuBlur);",
        "bokeh(seen, radius)",
        "uniform sampler2D DepthMap;",
    ] {
        assert!(glsl.contains(part), "{part}");
    }
}

#[test]
fn it_reads_the_light_maps_with_the_ranges_they_are_painted_with() {
    let lights = LightMapConfig {
        wash_range: 0.7,
        bloom_range: 2.5,
        ember_reach: 6.0,
        ..LightMapConfig::DEFAULT
    };
    let glsl = plain(&GradeConfig {
        lights,
        ..GradeConfig::default()
    });
    for constant in [
        "WASH_RANGE = 0.7;",
        "BLOOM_RANGE = 2.5;",
        "EMBER_REACH = 6.0;",
    ] {
        assert!(glsl.contains(constant), "{constant}");
    }
}

#[test]
fn a_game_sets_its_air_its_moon_and_its_fire() {
    let glsl = plain(&GradeConfig {
        haze: HazeConfig {
            start: 0.25,
            ..HazeConfig::default()
        },
        moon: MoonConfig {
            strength: 0.9,
            ..MoonConfig::default()
        },
        fire: FireLook {
            warm: [0.2, 1.0, 0.3],
            ..FireLook::default()
        },
        ..GradeConfig::DEFAULT
    });
    assert!(glsl.contains("smoothstep(0.25, 0.75, gap)"));
    assert!(glsl.contains("const float MOON_TONE = 0.9;"));
    assert!(glsl.contains("const vec3 POOL_COLOUR = vec3(0.2, 1.0, 0.3);"));
}

#[test]
fn the_effect_of_the_game_replaces_the_one_that_does_nothing() {
    let dizzy = ScreenEffect {
        glsl: "vec2 effectWarp(vec2 p) { return p + Dizzy; }".to_owned(),
        uniforms: vec![UniformDesc::new("Dizzy", UniformType::Float1)],
    };
    let glsl = fragment(&GradeConfig::DEFAULT, &dizzy);
    assert!(glsl.contains(&dizzy.glsl) && !glsl.contains(NO_EFFECT_GLSL));
    assert_eq!(glsl.matches("vec2 effectWarp").count(), 1);
}

#[test]
fn a_look_starts_plain() {
    let look = FrameLook::default();
    assert_eq!(
        (look.grade, look.night, look.blur),
        (PhaseGrade::NEUTRAL, 0.0, 0.0)
    );
    assert!(look.depth.is_none() && look.glow.is_none() && look.lamps.is_none());
}
