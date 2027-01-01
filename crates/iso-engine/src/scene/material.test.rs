use iso_engine_core::assets::{
    AssetEntry, AssetKind, AssetManifest, InkBox, MANIFEST_SCHEMA_VERSION, SpriteAnchor,
    SpriteFrame, SpriteLayout,
};
use iso_engine_core::scene_order::DrawKey;
use iso_engine_core::water::Wake;

use super::*;
use crate::gpu::{GpuSuite, check};
use crate::lights::{Lamp, LightView};
use crate::scene::{CloudConfig, CloudShadows, WaterLook};
use crate::sprites::{ATLAS_TEXTURE, SpriteAtlas, SpriteConfig, SpriteDraw, draw_sorted};

const LIGHT: ShadingConfig = ShadingConfig::DEFAULT;
const CLAY: Color = Color::new(0.8, 0.4, 0.2, 1.0);
const NOON: SceneLight = SceneLight {
    sun: Vec3::Z,
    moon: 0.0,
    relief: 1.0,
    shade: Color::new(0.0, 0.0, 0.0, 0.0),
    lamps: None,
};

#[test]
fn the_picture_stays_opaque_whatever_is_drawn_on_it() {
    let keep = BlendState::new(Equation::Add, BlendFactor::Zero, BlendFactor::One);
    assert_eq!(scene_pipeline().alpha_blend, Some(keep));
}

#[test]
fn the_ground_keeps_its_colour_under_a_high_sun() {
    let sun = LIGHT.sun(vec3(0.6049, 0.1562, 0.7809));
    let top = LIGHT.ambient + sun.w * sun.z;
    assert!((top - 1.0).abs() < 1e-3, "{top}");
    assert!((sun.truncate().length() - 1.0).abs() < 1e-5);
}

#[test]
fn a_low_sun_leaves_the_ground_a_little_in_shade() {
    let sun = LIGHT.sun(vec3(0.3287, 0.7716, 0.5446));
    assert!(LIGHT.ambient + sun.w * sun.z < 1.0);
}

#[test]
fn a_sun_from_nowhere_is_overhead() {
    assert_eq!(LIGHT.sun(Vec3::ZERO).truncate(), Vec3::Z);
}

fn frame(index: u32) -> SpriteFrame {
    SpriteFrame {
        x: index * 20,
        y: 0,
        width: 16,
        height: 16,
    }
}

/// A page with its colours over its normals: a white square, and clay that faces up, right, left and nowhere.
fn page() -> Image {
    let mut image = Image::gen_image_color(128, 48, BLANK);
    let facing = [None, Some(Vec3::Z), Some(Vec3::X), Some(Vec3::NEG_X), None];
    for (index, normal) in facing.into_iter().enumerate() {
        let left = index as u32 * 20;
        let colour = if index == 0 { WHITE } else { CLAY };
        for (x, y) in (0..16).flat_map(|x| (0..16).map(move |y| (x, y))) {
            image.set_pixel(left + x, y, colour);
        }
        let Some(normal) = normal else { continue };
        let coded = ((normal + 1.0) / 2.0).extend(1.0);
        for (x, y) in (0..8).flat_map(|x| (0..8).map(move |y| (x, y))) {
            image.set_pixel(left / 2 + x, 32 + y, Color::from_vec(coded));
        }
    }
    image
}

fn atlas() -> SpriteAtlas {
    let white = AssetEntry {
        id: "/white.png".to_owned(),
        kind: AssetKind::Entity,
        source: "/white.png".to_owned(),
        data_tiles: None,
        frame: Some(frame(0)),
        frames: None,
        texture: None,
        texture_size: None,
        sheet: None,
        anchor: SpriteAnchor { x: 0.5, y: 1.0 },
        ink: Some(InkBox {
            x: -0.5,
            y: -1.0,
            width: 1.0,
            height: 1.0,
        }),
        color_variants: 1,
        sway: None,
    };
    let manifest = AssetManifest {
        schema_version: MANIFEST_SCHEMA_VERSION,
        atlas: "atlas.png".to_owned(),
        atlas_size: SpriteFrame {
            x: 0,
            y: 0,
            width: 128,
            height: 48,
        },
        entries: vec![white],
    };
    let config = SpriteConfig {
        white_patch: "/white.png",
        ..SpriteConfig::DEFAULT
    };
    let page = Texture2D::from_image(&page());
    SpriteAtlas::with_config(config, vec![page], vec![(0, 0)], Vec::new(), &manifest)
}

/// The shader, kept until the process ends: what is drawn with it reaches the GPU late.
fn shader(config: SceneConfig, cover: f32) -> &'static SceneMaterial {
    let map = Image::gen_image_color(4, 4, Color::new(0.0, 0.0, 0.0, cover));
    let map = Box::leak(Box::new(Texture2D::from_image(&map)));
    Box::leak(Box::new(
        SceneMaterial::load(config, map).expect("it loads"),
    ))
}

fn quad(x: f64) -> [(f64, f64); 4] {
    [(x, 20.0), (x + 40.0, 20.0), (x + 40.0, 60.0), (x, 60.0)]
}

fn at(depth: f64) -> DrawKey {
    DrawKey { depth, layer: 3 }
}

fn sprite(index: u32, x: f64) -> SpriteDraw {
    let place = SpriteLayout {
        x,
        y: 20.0,
        width: 40.0,
        height: 40.0,
    };
    SpriteDraw::whole(at(1.0), ATLAS_TEXTURE, frame(index), place)
}

/// The picture after drawing `draws` on black.
async fn drawn(scene: &SceneMaterial, light: &SceneLight<'_>, mut draws: Vec<SpriteDraw>) -> Image {
    next_frame().await;
    set_default_camera();
    clear_background(BLACK);
    scene.set_light(light, (screen_width(), screen_height()));
    let mut atlas = atlas();
    draw_sorted(&mut atlas, Some(scene.material()), &mut draws);
    std::mem::forget(atlas);
    get_screen_data()
}

fn pixel(shot: &Image, x: u32, y: u32) -> Vec3 {
    let colour = shot.get_pixel(x, u32::from(shot.height) - 1 - y);
    vec3(colour.r, colour.g, colour.b)
}

/// The mean colour of the square whose left side is `x`.
fn mean(shot: &Image, x: u32) -> Vec3 {
    let points = (0..30).flat_map(|dx| (0..30).map(move |dy| (x + 5 + dx, 25 + dy)));
    points.map(|(x, y)| pixel(shot, x, y)).sum::<Vec3>() / 900.0
}

#[track_caller]
fn assert_near(seen: Vec3, wanted: Vec3) {
    assert!(
        (seen - wanted).abs().max_element() < 0.02,
        "{seen} is not {wanted}"
    );
}

fn clay() -> Vec3 {
    vec3(CLAY.r, CLAY.g, CLAY.b)
}

async fn the_sun_lights_what_faces_it() {
    let scene = shader(SceneConfig::DEFAULT, 0.0);
    let squares = || {
        (1..5)
            .map(|index| sprite(index, f64::from(index) * 50.0))
            .collect()
    };
    let shot = drawn(scene, &NOON, squares()).await;
    let in_shade = clay() * LIGHT.ambient.powf(0.4545);
    assert_near(mean(&shot, 50), clay());
    assert_near(mean(&shot, 100), in_shade);
    assert_near(mean(&shot, 200), clay());

    let moonlit = SceneLight { moon: 1.0, ..NOON };
    let night = drawn(scene, &moonlit, squares()).await;
    assert!(mean(&night, 50).z > mean(&shot, 50).z + 0.05);
}

async fn a_fire_warms_what_looks_at_it() {
    let scene = shader(SceneConfig::DEFAULT, 0.0);
    let mut lamps = LightMap::new();
    let fire = Lamp {
        x: 145.0,
        y: 40.0,
        intensity: 0.6,
        radius: 3.0,
        cold: false,
    };
    let view = LightView {
        screen: (screen_width(), screen_height()),
        tile: (64.0, 32.0),
    };
    lamps.paint_aim(&[fire], &[], view);
    let lamps = Box::leak(Box::new(lamps));
    let light = SceneLight {
        lamps: Some(lamps),
        ..NOON
    };
    let shot = drawn(scene, &light, vec![sprite(2, 100.0), sprite(2, 150.0)]).await;
    let dark = drawn(scene, &NOON, vec![sprite(2, 100.0), sprite(2, 150.0)]).await;
    let warmer = |x| mean(&shot, x).x - mean(&dark, x).x;
    let (facing, turned) = (warmer(100), warmer(150));
    assert!(facing > 0.05, "it faces the fire: {facing}");
    assert!(turned <= 0.0, "its back is to the fire: {turned}");
}

async fn shadows_come_from_the_map_in_their_colour() {
    let scene = shader(SceneConfig::DEFAULT, 1.0);
    let light = SceneLight {
        shade: Color::new(0.1, 0.2, 0.6, 0.0),
        ..NOON
    };
    let shadow = SpriteDraw::ground_shadow(at(2.0), quad(50.0), [(0.5, 0.5); 4], 0.5);
    let shot = drawn(scene, &light, vec![sprite(1, 50.0), shadow]).await;
    assert_near(mean(&shot, 50), (clay() + vec3(0.1, 0.2, 0.6)) / 2.0);
}

async fn what_is_seen_through_loses_pixels_and_not_colour() {
    let scene = shader(SceneConfig::DEFAULT, 0.0);
    let shot = drawn(scene, &NOON, vec![sprite(1, 50.0).see_through(0.5)]).await;
    assert_near(mean(&shot, 50), clay() / 2.0);
    let whole = (55..85).filter(|x| pixel(&shot, *x, 40).x > 0.7).count();
    assert!((10..20).contains(&whole), "{whole} of 30");
}

fn water(x: f64, shore: f32) -> SpriteDraw {
    let world = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    SpriteDraw::water(at(1.0), quad(x), world, [shore; 4])
}

const STILL: SceneWater = SceneWater {
    seconds: 2.0,
    wake: &[[0.0; 4]; WAKE_POINTS],
    view: ProjectionConfig {
        tile_width: 64.0,
        tile_height: 32.0,
        elevation_step: None,
        origin_x: 0.0,
        origin_y: 0.0,
    },
    level: -1.0,
};

async fn water_gets_darker_away_from_the_shore_and_foams_on_it() {
    let scene = shader(SceneConfig::DEFAULT, 0.0);
    scene.set_water(&STILL);
    let world = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    let draws = vec![
        water(0.0, 1.0),
        water(50.0, 6.0),
        water(100.0, 0.0),
        SpriteDraw::foam(at(2.0), quad(100.0), world, [0.0; 4]),
        SpriteDraw::wall_foam(at(2.0), quad(150.0), [(0.0, 0.0); 4]),
    ];
    let shot = drawn(scene, &NOON, draws).await;
    let [near, far, foam, wall] = [0, 50, 100, 150].map(|x| mean(&shot, x));
    assert!(near.y > far.y + 0.2, "{near} {far}");
    assert!(foam.x > near.x + 0.2, "{foam} {near}");
    assert!(wall.min_element() > 0.3, "{wall}");

    let lava = SceneConfig {
        water: WaterLook {
            deep: [0.9, 0.2, 0.0],
            lines: [0.0; 3],
            glint: 0.0,
            ..WaterLook::DEFAULT
        },
        ..SceneConfig::DEFAULT
    };
    let scene = shader(lava, 0.0);
    scene.set_water(&STILL);
    let shot = drawn(scene, &NOON, vec![water(50.0, 6.0)]).await;
    assert_near(mean(&shot, 50), vec3(0.9, 0.2, 0.0));
}

async fn a_swimmer_stirs_the_water_and_what_it_mirrors() {
    let scene = shader(SceneConfig::DEFAULT, 0.0);
    let mut wake = Wake::default();
    for step in 0..60 {
        wake.advance(16.0, Some((0.2 + step as f32 * 0.03, 1.0)));
    }
    let points = wake.points();
    let mirrored = || {
        let uv = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let corners = quad(50.0).to_vec();
        SpriteDraw::reflection(
            at(1.0),
            ATLAS_TEXTURE,
            frame(1),
            corners,
            uv.to_vec(),
            WHITE,
        )
    };
    let draws = || vec![water(0.0, 6.0), mirrored()];
    scene.set_page_uv((1.0, 1.0));
    scene.set_water(&STILL);
    let still = drawn(scene, &NOON, draws()).await;
    scene.set_water(&SceneWater {
        wake: &points,
        ..STILL
    });
    let stirred = drawn(scene, &NOON, draws()).await;
    assert!(mean(&stirred, 0).x > mean(&still, 0).x + 0.02, "it foams");
    assert!(mean(&still, 50).x > 0.3, "the water mirrors");
}

async fn clouds_darken_what_is_under_them() {
    next_frame().await;
    set_default_camera();
    clear_background(WHITE);
    let pattern = Texture2D::from_image(&Image::gen_image_color(4, 4, WHITE));
    let mut clouds = CloudShadows::new(pattern);
    clouds.advance(500.0);
    let screen = (f64::from(screen_width()), f64::from(screen_height()));
    clouds.draw((0.0, 0.0), (64.0, 32.0), screen);
    let shot = get_screen_data();
    std::mem::forget(clouds);
    assert_near(
        mean(&shot, 50),
        Vec3::splat(1.0 - CloudConfig::DEFAULT.opacity),
    );
}

#[test]
fn the_scene_is_shaded() {
    GpuSuite::DEFAULT.run(
        "scene::material::tests::the_scene_is_shaded",
        &[
            ("the sun and the moon", || {
                check(the_sun_lights_what_faces_it())
            }),
            ("a fire", || check(a_fire_warms_what_looks_at_it())),
            ("shadows", || {
                check(shadows_come_from_the_map_in_their_colour())
            }),
            ("seeing through", || {
                check(what_is_seen_through_loses_pixels_and_not_colour())
            }),
            ("water", || {
                check(water_gets_darker_away_from_the_shore_and_foams_on_it())
            }),
            ("a swimmer", || {
                check(a_swimmer_stirs_the_water_and_what_it_mirrors())
            }),
            ("clouds", || check(clouds_darken_what_is_under_them())),
        ],
    );
}
