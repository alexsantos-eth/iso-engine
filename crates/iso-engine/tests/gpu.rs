use iso_engine::gpu::{GpuSuite, check};
use iso_engine::lights::{
    GlowMaterial, GlowTarget, Lamp, LightMap, LightView, PaneLight, depth_span,
};
use iso_engine::macroquad::models::{Mesh, Vertex, draw_mesh};
use iso_engine::macroquad::prelude::*;
use iso_engine::presentation::{
    DEPTH_MIN, DEPTH_SPAN, DepthFrame, DepthMap, DepthMaterial, DepthStamp, Focus, FrameLook,
    GradeConfig, GradeMaterial, PhaseGrade, SceneTarget, ScreenEffect,
};
use iso_engine::projection::{GridPoint, ProjectionConfig};
use iso_engine::scene_order::DrawKey;

const GREY: Color = Color::new(0.5, 0.5, 0.5, 1.0);

/// A scene filled by `draw`, ready to be presented.
fn scene(draw: impl FnOnce()) -> SceneTarget {
    let scene = SceneTarget::new(screen_width(), screen_height());
    scene.begin();
    clear_background(GREY);
    draw();
    scene
}

/// Macroquad draws late, so a material must outlive the frame it is used in: these are never freed.
fn grade_with(effect: &ScreenEffect) -> &'static GradeMaterial {
    Box::leak(Box::new(
        GradeMaterial::load(GradeConfig::DEFAULT, effect).expect("the grade loads"),
    ))
}

fn depth_pass() -> &'static DepthMaterial {
    Box::leak(Box::new(DepthMaterial::load().expect("depth loads")))
}

/// The colour of the screen at a share of its width and height from the top left.
fn seen(x: f32, y: f32) -> [f32; 3] {
    let shot = get_screen_data();
    let (w, h) = (shot.width() as f32, shot.height() as f32);
    let color = shot.get_pixel((x * w) as u32, ((1.0 - y) * h) as u32);
    [color.r, color.g, color.b]
}

/// A frame whose feet are `row` pixels from the top.
fn frame_at(row: f64) -> DepthFrame {
    let view = ProjectionConfig {
        tile_width: 40.0,
        tile_height: 20.0,
        elevation_step: Some(16.0),
        origin_x: 0.0,
        origin_y: row,
    };
    DepthFrame::new(view, 0.0, screen_height(), GridPoint { x: 0.0, y: 0.0 })
}

/// A rectangle whose vertices go through `dress`.
fn rectangle(area: Rect, color: Color, dress: impl Fn(&mut Vertex)) {
    let corners = [
        (area.x, area.y),
        (area.right(), area.y),
        (area.right(), area.bottom()),
        (area.x, area.bottom()),
    ];
    let vertices = corners
        .map(|(x, y)| {
            let mut vertex = Vertex::new(x, y, 0.0, 0.0, 0.0, color);
            dress(&mut vertex);
            vertex
        })
        .into();
    draw_mesh(&Mesh {
        vertices,
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    });
}

/// The stamp of something that stands `row` pixels under the origin of `frame`.
fn standing(frame: &DepthFrame, row: f64) -> DepthStamp {
    frame.stamp(
        DrawKey {
            depth: row,
            layer: 0,
        },
        Focus::Standing,
    )
}

async fn without_a_material_the_scene_arrives_as_it_is() {
    scene(|| clear_background(RED)).present(None, &FrameLook::default());
    let [r, g, b] = seen(0.5, 0.5);
    assert!(r > 0.85 && g < 0.25 && b < 0.3, "{r} {g} {b}");
}

async fn the_neutral_grade_keeps_the_middle_and_darkens_the_corners() {
    scene(|| {}).present(
        Some(grade_with(&ScreenEffect::default())),
        &FrameLook::default(),
    );
    let middle = seen(0.5, 0.5);
    assert!(
        middle.iter().all(|c| (c - GREY.r).abs() < 0.01),
        "{middle:?}"
    );
    assert!(seen(0.01, 0.02)[0] < middle[0] - 0.03);
}

async fn the_depth_map_holds_how_far_each_thing_is() {
    let map = DepthMap::new(screen_width(), screen_height());
    let frame = frame_at(0.0);
    let stamp = standing(&frame, 50.0);
    map.begin(depth_pass(), &frame);
    rectangle(Rect::new(0.0, 0.0, 100.0, 100.0), WHITE, |vertex| {
        stamp.over(vertex);
    });
    map.end();
    set_default_camera();
    let image = map.texture().get_texture_data();
    let texels = image.get_image_data();
    let drawn: Vec<_> = texels.iter().filter(|texel| texel[2] > 0).collect();
    let share = drawn.len() as f32 / texels.len() as f32;
    let expected = 100.0 * 100.0 / (screen_width() * screen_height());
    assert!((share - expected).abs() < 0.01, "{share} of {expected}");
    let code = f32::from(u16::from_be_bytes([drawn[0][0], drawn[0][1]]));
    let depth = code / 65535.0 * DEPTH_SPAN + DEPTH_MIN;
    assert!((depth - 50.0 / screen_height()).abs() < 1e-3, "{depth}");
}

/// Nothing is drawn in the map, so each pixel is as far as its height on the screen says.
async fn what_is_out_of_focus_blurs() {
    let scene = scene(|| {
        draw_rectangle(0.0, 0.0, screen_width() / 2.0, screen_height(), BLACK);
    });
    let map = DepthMap::new(screen_width(), screen_height());
    map.begin(depth_pass(), &frame_at(0.0));
    map.end();
    let grade = grade_with(&ScreenEffect::default());
    let beside_the_edge = 0.5 + 1.5 / screen_width();
    let mut shades = Vec::new();
    for feet in [0.1, 0.9] {
        let frame = frame_at(f64::from(screen_height()) * feet);
        scene.present(
            Some(grade),
            &FrameLook {
                depth: Some((&map, &frame)),
                ..FrameLook::default()
            },
        );
        shades.push(seen(beside_the_edge, 0.1)[0]);
    }
    assert!(shades[0] > shades[1] + 0.03, "{shades:?}");
}

async fn a_lamp_lights_the_night_around_it() {
    let lamp = Lamp {
        x: screen_width() / 2.0,
        y: screen_height() / 2.0,
        intensity: 0.3,
        radius: 3.0,
        cold: false,
    };
    let pane = PaneLight {
        lamp,
        out: vec2(1.0, 0.0),
    };
    let view = LightView {
        screen: (screen_width(), screen_height()),
        tile: (40.0, 20.0),
    };
    let mut lights = LightMap::new();
    lights.paint_aim(&[], &[], view);
    lights.paint_aim(&[lamp], &[pane], view);
    lights.paint_glow(&[], &[], view, 0.3);
    lights.paint_glow(&[lamp], &[pane], view, 0.3);
    let aim = lights.aim().get_texture_data();
    assert!(aim.get_image_data().iter().any(|texel| *texel != [128; 4]));

    let night = PhaseGrade {
        tint: Color::new(0.3, 0.4, 0.7, 1.0),
        ..PhaseGrade::NEUTRAL
    };
    scene(|| {}).present(
        Some(grade_with(&ScreenEffect::default())),
        &FrameLook {
            grade: night,
            night: 1.0,
            lamps: Some(&lights),
            ..FrameLook::default()
        },
    );
    let (near, far) = (seen(0.5, 0.5), seen(0.9, 0.5));
    assert!(near[0] > far[0] + 0.2, "{near:?} {far:?}");
    assert!(near[0] - far[0] > near[2] - far[2], "the light is warm");
}

async fn what_stands_in_front_covers_the_light() {
    let frame = frame_at(0.0);
    let map = DepthMap::new(screen_width(), screen_height());
    map.begin(depth_pass(), &frame);
    let near = standing(&frame, 150.0);
    let half = screen_width() / 2.0;
    rectangle(
        Rect::new(0.0, 0.0, half, screen_height()),
        WHITE,
        |vertex| {
            near.over(vertex);
        },
    );
    map.end();

    let mut target = GlowTarget::new(10.0, 10.0);
    assert!(target.resize(screen_width(), screen_height()));
    assert!(!target.resize(screen_width(), screen_height()));
    target.begin();
    let glow = Box::leak(Box::new(GlowMaterial::load().expect("glow loads")));
    glow.aim(&map, &frame);
    glow.begin();
    let span = depth_span(standing(&frame, 50.0), false);
    let all = Rect::new(0.0, 0.0, screen_width(), screen_height());
    rectangle(all, WHITE, |vertex| vertex.normal = span.extend(0.0));
    glow.end();

    scene(|| {}).present(
        Some(grade_with(&ScreenEffect::default())),
        &FrameLook {
            glow: Some(&target),
            ..FrameLook::default()
        },
    );
    let (covered, lit) = (seen(0.25, 0.5)[0], seen(0.75, 0.5)[0]);
    assert!(covered < 0.6 && lit > 0.95, "{covered} {lit}");
}

async fn the_effect_of_the_game_runs_in_the_last_pass() {
    let effect = ScreenEffect {
        glsl: r#"
uniform float Sick;
vec2 effectWarp(vec2 point) { return point; }
vec3 effectScene(vec3 colour, vec2 point) { return colour; }
vec3 effectTone(vec3 colour, vec2 point) { return mix(colour, vec3(0.0, 1.0, 0.0), Sick); }
"#
        .to_owned(),
        uniforms: vec![UniformDesc::new("Sick", UniformType::Float1)],
    };
    let grade = grade_with(&effect);
    grade.set_effect("Sick", 1.0f32);
    scene(|| {}).present(Some(grade), &FrameLook::default());
    let [r, g, b] = seen(0.5, 0.5);
    assert!(r < 0.05 && g > 0.95 && b < 0.05, "{r} {g} {b}");
}

async fn a_broken_shader_is_an_error_and_not_a_crash() {
    let broken = ScreenEffect {
        glsl: "this is not GLSL".to_owned(),
        uniforms: Vec::new(),
    };
    let error = GradeMaterial::load(GradeConfig::DEFAULT, &broken)
        .err()
        .expect("the driver rejects it");
    assert!(error.to_string().starts_with("the grade shader does not"));
}

#[test]
fn shaders_draw_what_they_promise() {
    GpuSuite::DEFAULT.run(
        "shaders_draw_what_they_promise",
        &[
            ("the scene arrives as it is", || {
                check(without_a_material_the_scene_arrives_as_it_is())
            }),
            ("the neutral grade", || {
                check(the_neutral_grade_keeps_the_middle_and_darkens_the_corners())
            }),
            ("the depth map", || {
                check(the_depth_map_holds_how_far_each_thing_is())
            }),
            ("depth of field", || check(what_is_out_of_focus_blurs())),
            ("lamps at night", || {
                check(a_lamp_lights_the_night_around_it())
            }),
            ("covered light", || {
                check(what_stands_in_front_covers_the_light())
            }),
            ("the game's effect", || {
                check(the_effect_of_the_game_runs_in_the_last_pass())
            }),
            ("a broken shader", || {
                check(a_broken_shader_is_an_error_and_not_a_crash())
            }),
        ],
    );
}
