//! A forest of sprites: one atlas, draw order, shadows, smoke, and trees that sway and turn see-through.
//!
//! Run it with `cargo run --example forest`. Move with WASD or the arrow keys. Set `ISO_ENGINE_SHOT=shot.png` to save
//! the thirtieth frame and quit.

use iso_engine::assets::{
    AssetEntry, AssetKind, AssetManifest, InkBox, MANIFEST_SCHEMA_VERSION, SpriteAnchor,
    SpriteFrame, SwayParams, ink_layout, sway_band,
};
use iso_engine::camera::CAMERA_FOLLOW_HALF_LIFE_MS;
use iso_engine::macroquad::prelude as mq;
use iso_engine::prelude::*;
use iso_engine::projection::voxel_faces;
use iso_engine::scene_order::{Occludee, OcclusionFades, scene_key};
use iso_engine::sprites::{ATLAS_TEXTURE, SpriteAtlas, SpriteConfig, SpriteDraw, draw_sorted};
use iso_engine::wind::{WindConfig, sway_phase};

mod land;
use land::{LIMITS, TILE, draw_column};

/// The layers of what shares a cell: first the shadows, then what stands there.
const SHADOW_LAYER: i32 = 1;
const STANDING_LAYER: i32 = SpriteConfig::DEFAULT.standing_layer;

/// The name of a sprite, its frame in the atlas, and its place on a tile, in widths of a tile.
type Artwork = (&'static str, SpriteFrame, InkBox);

const fn art(name: &'static str, x: u32, size: (u32, u32), ink: [f64; 4]) -> Artwork {
    let (width, height) = size;
    let frame = SpriteFrame {
        x,
        y: 0,
        width,
        height,
    };
    let [x, y, width, height] = ink;
    let ink = InkBox {
        x,
        y,
        width,
        height,
    };
    (name, frame, ink)
}

const WHITE: Artwork = art(
    SpriteConfig::DEFAULT.white_patch,
    0,
    (8, 8),
    [0.0, 0.0, 0.1, 0.1],
);
const TREE: Artwork = art("/tree.png", 16, (96, 160), [-0.6, -1.9, 1.2, 2.0]);
const HERO: Artwork = art("/hero.png", 128, (40, 64), [-0.2, -0.6, 0.4, 0.64]);
/// The crown of a tree, over the cut, leans up to 4 pixels for each point of wind.
const SWAY: SwayParams = SwayParams {
    cut: 0.62,
    amplitude: 4.0,
    period: 3_200.0,
};
const ATLAS: [Artwork; 3] = [WHITE, TREE, HERO];
const ATLAS_SIZE: (u16, u16) = (176, 160);

/// Paints a round ball of `radius` pixels, lit from the upper left.
fn ball(image: &mut mq::Image, (x, y): (f32, f32), radius: f32, color: mq::Color) {
    let (width, height) = (u32::from(image.width), u32::from(image.height));
    for (px, py) in (0..width).flat_map(|x| (0..height).map(move |y| (x, y))) {
        let (dx, dy) = ((px as f32 - x) / radius, (py as f32 - y) / radius);
        if dx * dx + dy * dy <= 1.0 {
            let light = 0.86 - 0.16 * (dx + dy);
            image.set_pixel(px, py, land::darker(color, light));
        }
    }
}

/// The artwork, painted here so that the example needs no files. A game loads its own.
fn paint() -> mq::Image {
    let mut image = mq::Image::gen_image_color(ATLAS_SIZE.0, ATLAS_SIZE.1, mq::BLANK);
    for (x, y) in (0..8).flat_map(|x| (0..8).map(move |y| (x, y))) {
        image.set_pixel(x, y, mq::WHITE);
    }
    let (bark, leaves) = (mq::Color::from_hex(0x8a5a3c), mq::Color::from_hex(0x5f9e4f));
    for step in 0..12 {
        ball(&mut image, (64.0, 100.0 + 4.0 * step as f32), 8.0, bark);
    }
    for (x, y, radius) in [(44.0, 76.0, 27.0), (84.0, 76.0, 27.0), (64.0, 40.0, 38.0)] {
        ball(&mut image, (x, y), radius, leaves);
    }
    let (coat, skin) = (mq::Color::from_hex(0xd9653b), mq::Color::from_hex(0xf2c79b));
    for step in 0..6 {
        ball(&mut image, (148.0, 34.0 + 3.0 * step as f32), 12.0, coat);
    }
    ball(&mut image, (148.0, 16.0), 14.0, skin);
    image
}

/// What a packing tool would write next to the atlas.
fn manifest() -> AssetManifest {
    let entry = |(name, frame, ink): Artwork| AssetEntry {
        id: name.to_owned(),
        kind: AssetKind::Entity,
        source: name.to_owned(),
        data_tiles: None,
        frame: Some(frame),
        frames: None,
        texture: None,
        texture_size: None,
        sheet: None,
        anchor: SpriteAnchor { x: 0.5, y: 1.0 },
        ink: Some(ink),
        color_variants: 1,
        sway: None,
    };
    AssetManifest {
        schema_version: MANIFEST_SCHEMA_VERSION,
        atlas: "atlas.png".to_owned(),
        atlas_size: SpriteFrame {
            x: 0,
            y: 0,
            width: u32::from(ATLAS_SIZE.0),
            height: u32::from(ATLAS_SIZE.1),
        },
        entries: ATLAS.map(entry).into(),
    }
}

/// A soft shadow under what stands at `at`, `width` pixels wide.
fn shadow(at: ScreenPoint, key: DrawKey, width: f64) -> SpriteDraw {
    let round = [[1.0, 0.0], [0.0, 1.0]];
    let key = DrawKey {
        layer: SHADOW_LAYER,
        ..key
    };
    SpriteDraw::ground_ellipse(key, at, width, width / 2.0, 0.45, round, Vec::new())
}

/// Smoke that rises from `at` and fades away.
fn smoke(at: ScreenPoint, key: DrawKey, scale: f64) -> impl Iterator<Item = SpriteDraw> {
    (0..7).map(move |puff| {
        let age = (mq::get_time() * 0.25 + f64::from(puff) / 7.0).fract();
        let size = 0.12 + 0.25 * age;
        let mut faces = voxel_faces(size, 64.0 * scale, 32.0 * scale, 32.0 * scale);
        let drift = (age * 5.0 + f64::from(puff)).sin() * 8.0 * scale;
        for side in [&mut faces.top, &mut faces.left, &mut faces.right] {
            for corner in side.iter_mut() {
                *corner = (
                    corner.0 + at.x + drift,
                    corner.1 + at.y - 90.0 * age * scale,
                );
            }
        }
        let fade = (1.0 - age) as f32 * 0.8;
        let grey = |light| mq::Color::new(light, light, light, fade);
        let colours = [grey(0.95), grey(0.75), grey(0.85)];
        SpriteDraw::voxel(key, faces, colours).cloud_seeded(puff + 1)
    })
}

fn has_tree(column: &TerrainColumn) -> bool {
    let WorldCoord { x, y } = column.coord;
    column.surface == BasicMaterial::Cover && (x * 7 + y * 13 + x * y).rem_euclid(7) == 3
}

fn window() -> mq::Conf {
    mq::Conf {
        window_title: "iso-engine: forest".to_owned(),
        window_width: 1200,
        window_height: 760,
        ..Default::default()
    }
}

#[iso_engine::macroquad::main(window)]
async fn main() {
    let shot = std::env::var("ISO_ENGINE_SHOT").ok();
    let land = TerrainGenerator::new(TerrainConfig {
        seed: 5,
        height_scale: 12.0,
        ..TerrainConfig::default()
    })
    .expect("a valid landscape");

    let image = paint();
    let page = mq::Texture2D::from_image(&image);
    let mut atlas = SpriteAtlas::new(vec![page], vec![(0, 0)], Vec::new(), &manifest());
    atlas.measure_cover(
        u32::from(image.width),
        u32::from(image.height),
        &image.bytes,
    );

    let mut fades: OcclusionFades = OcclusionFades::default();
    let mut hero = GridPoint { x: 0.0, y: 0.0 };
    let mut camera = Camera {
        x: 0.0,
        y: 0.0,
        zoom: 1.4,
    };
    let wind = WindConfig::DEFAULT;
    let mut time_ms = 0.0;
    let mut frame = 0;

    loop {
        let elapsed_ms = f64::from(mq::get_frame_time()) * 1000.0;
        time_ms += elapsed_ms;
        let held = |a, b| mq::is_key_down(a) || mq::is_key_down(b);
        let step = ScreenDirections {
            up: held(mq::KeyCode::W, mq::KeyCode::Up),
            down: held(mq::KeyCode::S, mq::KeyCode::Down),
            left: held(mq::KeyCode::A, mq::KeyCode::Left),
            right: held(mq::KeyCode::D, mq::KeyCode::Right),
        }
        .on_ground();
        hero.x += step.x * elapsed_ms * 0.004;
        hero.y += step.y * elapsed_ms * 0.004;
        camera = follow_camera(camera, hero, elapsed_ms, LIMITS, CAMERA_FOLLOW_HALF_LIFE_MS);
        let screen = ScreenSize {
            width: f64::from(mq::screen_width()),
            height: f64::from(mq::screen_height()),
        };
        let view = camera_transform(camera, screen, TILE);
        let tile_width = TILE.tile_width * view.scale;
        let place = |at: GridPoint| {
            let column = land.column_at(WorldCoord {
                x: at.x.round() as i32,
                y: at.y.round() as i32,
            });
            let point = project_block(at, f64::from(column.elevation), TILE);
            let on_screen = ScreenPoint {
                x: point.screen_x * view.scale + view.x,
                y: point.screen_y * view.scale + view.y,
            };
            let elevation = f64::from(column.elevation);
            let key = scene_key(at.x, at.y, elevation, STANDING_LAYER, TILE.tile_height);
            (on_screen, key)
        };

        mq::clear_background(mq::Color::from_rgba(37, 52, 70, 255));
        let (centre_x, centre_y) = (camera.x.round() as i32, camera.y.round() as i32);
        let mut columns: Vec<TerrainColumn> = (-22..=22)
            .flat_map(|dx| (-22..=22).map(move |dy| (centre_x + dx, centre_y + dy)))
            .map(|(x, y)| land.column_at(WorldCoord { x, y }))
            .collect();
        columns.sort_by_key(|column| std::cmp::Reverse(column.coord.x + column.coord.y));

        // Everything that stands goes in one queue, in any order: the keys say who covers whom.
        let (at, key) = place(hero);
        let body = ink_layout(at, HERO.2, tile_width);
        let seen = Occludee { area: body, key };
        let mut queue = vec![
            shadow(at, key, tile_width * 0.5),
            SpriteDraw::whole(key, ATLAS_TEXTURE, HERO.1, body),
        ];
        fades.begin(elapsed_ms);
        for column in columns {
            let WorldCoord { x, y } = column.coord;
            let drop_to = |x, y| column.elevation - land.height_at(WorldCoord { x, y });
            let drop = [drop_to(x - 1, y), drop_to(x, y - 1)];
            draw_column(column, view, mq::WHITE, drop);
            if !has_tree(&column) {
                continue;
            }
            let (at, key) = place(GridPoint {
                x: f64::from(x),
                y: f64::from(y),
            });
            let Some((frame, layout)) = atlas.standing(TREE.0, at, tile_width) else {
                continue;
            };
            let share = atlas
                .cover_mask(TREE.0)
                .map_or(0.0, |mask| mask.share_over(body, layout, layout));
            let opacity = fades.opacity(&format!("{x},{y}"), seen.hidden_by(key, share)) as f32;
            queue.push(shadow(at, key, tile_width));
            // The trunk stays still and the crown leans with the wind.
            let phase = sway_phase(&format!("{x},{y}"));
            let lean = wind.sway(&SWAY, phase, time_ms, wind.strength) * view.scale;
            for (lean, top) in [(0.0, false), (lean, true)] {
                let part = sway_band(layout, SWAY.cut, lean, top);
                let tree = SpriteDraw::band(key, ATLAS_TEXTURE, frame, layout, part);
                queue.push(tree.see_through(opacity));
            }
        }
        let (at, key) = place(GridPoint { x: 2.0, y: -3.0 });
        queue.extend(smoke(at, key, view.scale));
        draw_sorted(&mut atlas, None, &mut queue);

        mq::draw_text(
            "WASD to walk. Trees let you see who is behind them.",
            16.0,
            28.0,
            24.0,
            mq::WHITE,
        );
        frame += 1;
        if frame == 30
            && let Some(path) = &shot
        {
            mq::get_screen_data().export_png(path);
            return;
        }
        mq::next_frame().await;
    }
}
