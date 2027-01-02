//! A toy boat on a lake: the scene shader paints the water, its foam and the wake, and shades a sprite with its normals.
//!
//! Run it with `cargo run --example lake`. Steer with WASD or the arrow keys. Set `ISO_ENGINE_SHOT=shot.png` to save
//! the hundredth frame and quit.

use iso_engine::assets::{
    AssetEntry, AssetKind, AssetManifest, InkBox, MANIFEST_SCHEMA_VERSION, SpriteAnchor,
    SpriteFrame, ink_layout,
};
use iso_engine::macroquad::prelude as mq;
use iso_engine::prelude::*;
use iso_engine::reflections::{Reflected, ReflectionSprite, ReflectionStyle, push_reflection};
use iso_engine::scene::{CloudShadows, SceneConfig, SceneLight, SceneMaterial, SceneWater};
use iso_engine::scene_order::scene_key;
use iso_engine::sprites::{ATLAS_TEXTURE, SpriteAtlas, SpriteConfig, SpriteDraw, draw_sorted};
use iso_engine::water::{ShoreField, Wake, WaterCell};

mod land;
use land::{LIMITS, TILE, draw_column};

/// Columns from the middle of the lake to the edge of the world.
const WORLD: i32 = 20;
/// The elevation of the water, one block under the land.
const WATER: i32 = -1;

/// The page holds its colours in the top two thirds and its normals, at half the size, below.
const PAGE: (u16, u16) = (128, 96);
const SAIL_BOAT: SpriteFrame = SpriteFrame {
    x: 16,
    y: 0,
    width: 64,
    height: 64,
};
const WHITE: SpriteFrame = SpriteFrame {
    x: 0,
    y: 0,
    width: 8,
    height: 8,
};
/// Where the boat is on its tile, in widths of a tile.
const BOAT_INK: InkBox = InkBox {
    x: -0.5,
    y: -0.83,
    width: 1.0,
    height: 1.0,
};

/// Paints a round shape and, under it on the page, the direction each of its points faces.
fn ball(image: &mut mq::Image, centre: (f32, f32), radius: (f32, f32), color: mq::Color) {
    for (x, y) in (0..SAIL_BOAT.width).flat_map(|x| (0..64).map(move |y| (x, y))) {
        let across = (x as f32 - centre.0) / radius.0;
        let down = (y as f32 - centre.1) / radius.1;
        if across * across + down * down > 1.0 {
            continue;
        }
        image.set_pixel(SAIL_BOAT.x + x, y, color);
        let toward = (1.0 - across * across - down * down).sqrt();
        // The screen seen from above: right is between two walls, and up is part height and part depth.
        let normal = mq::vec3(
            0.7 * across + 0.4 * toward,
            -0.7 * across + 0.4 * toward,
            0.8 * toward - 0.6 * down,
        );
        let coded = ((normal.normalize() + 1.0) / 2.0).extend(1.0);
        image.set_pixel(
            (SAIL_BOAT.x + x) / 2,
            64 + y / 2,
            mq::Color::from_vec(coded),
        );
    }
}

/// The artwork, painted here so that the example needs no files. A game loads its own.
fn paint() -> mq::Image {
    let mut image = mq::Image::gen_image_color(PAGE.0, PAGE.1, mq::BLANK);
    for (x, y) in (0..WHITE.width).flat_map(|x| (0..WHITE.height).map(move |y| (x, y))) {
        image.set_pixel(x, y, mq::WHITE);
    }
    let wood = mq::Color::from_hex(0xc0703f);
    ball(&mut image, (32.0, 52.0), (26.0, 10.0), wood);
    ball(&mut image, (32.0, 24.0), (3.0, 24.0), wood);
    ball(
        &mut image,
        (40.0, 26.0),
        (13.0, 18.0),
        mq::Color::from_hex(0xf6efe0),
    );
    image
}

/// What a packing tool would write next to the atlas.
fn manifest() -> AssetManifest {
    let entry = |name: &str, frame| AssetEntry {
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
        ink: Some(BOAT_INK),
        color_variants: 1,
        sway: None,
    };
    AssetManifest {
        schema_version: MANIFEST_SCHEMA_VERSION,
        atlas: "atlas.png".to_owned(),
        atlas_size: SpriteFrame {
            x: 0,
            y: 0,
            width: u32::from(PAGE.0),
            height: u32::from(PAGE.1),
        },
        entries: vec![
            entry(SpriteConfig::DEFAULT.white_patch, WHITE),
            entry("/boat.png", SAIL_BOAT),
        ],
    }
}

/// A few round clouds in a picture that can repeat.
fn cloud_pattern() -> mq::Texture2D {
    let mut image = mq::Image::gen_image_color(128, 128, mq::Color::new(1.0, 1.0, 1.0, 0.0));
    let puffs = [
        (34.0, 40.0, 17.0),
        (52.0, 36.0, 21.0),
        (70.0, 42.0, 15.0),
        (98.0, 98.0, 16.0),
    ];
    for (x, y) in (0..128).flat_map(|x| (0..128).map(move |y| (x, y))) {
        let inside =
            |(cx, cy, radius): (f32, f32, f32)| (x as f32 - cx).hypot(y as f32 - cy) < radius;
        if puffs.into_iter().any(inside) {
            image.set_pixel(x, y, mq::WHITE);
        }
    }
    mq::Texture2D::from_image(&image)
}

/// Whether a cell is water: a round lake with a wavy shore.
fn is_water(x: i32, y: i32) -> bool {
    let (x, y) = (f64::from(x), f64::from(y));
    x.hypot(y) < 9.5 + 1.6 * (y.atan2(x) * 3.0).sin()
}

fn column(x: i32, y: i32) -> TerrainColumn {
    let beach = (-1..=1).any(|dx| (-1..=1).any(|dy| is_water(x + dx, y + dy)));
    let (elevation, surface) = match (is_water(x, y), beach) {
        (true, _) => (WATER, BasicMaterial::Water),
        (false, true) => (0, BasicMaterial::Shore),
        (false, false) => (0, BasicMaterial::Cover),
    };
    TerrainColumn {
        coord: WorldCoord { x, y },
        elevation,
        surface,
        walkable: elevation == 0,
    }
}

fn window() -> mq::Conf {
    mq::Conf {
        window_title: "iso-engine: lake".to_owned(),
        window_width: 1200,
        window_height: 760,
        ..Default::default()
    }
}

#[iso_engine::macroquad::main(window)]
async fn main() {
    let shot = std::env::var("ISO_ENGINE_SHOT").ok();
    let page = mq::Texture2D::from_image(&paint());
    let mut atlas = SpriteAtlas::new(vec![page], vec![(0, 0)], Vec::new(), &manifest());
    // Nothing casts a baked shadow here, so the map of shadows is empty.
    let no_shadows = mq::Texture2D::from_image(&mq::Image::gen_image_color(1, 1, mq::BLANK));
    let scene = match SceneMaterial::load(SceneConfig::DEFAULT, &no_shadows) {
        Ok(scene) => Some(scene),
        Err(error) => {
            mq::warn!("the lake will be dry: {}", error);
            None
        }
    };
    let mut clouds = CloudShadows::new(cloud_pattern());
    let shore = ShoreField::new((-WORLD, -WORLD), (WORLD, WORLD), is_water);
    let mut wake = Wake::default();
    let mut boat = GridPoint { x: 5.0, y: 0.0 };
    let mut frame = 0;

    loop {
        let elapsed = if shot.is_some() {
            1.0 / 60.0
        } else {
            mq::get_frame_time()
        };
        let elapsed_ms = f64::from(elapsed) * 1000.0;
        let held = |a, b| mq::is_key_down(a) || mq::is_key_down(b);
        let steer = ScreenDirections {
            up: held(mq::KeyCode::W, mq::KeyCode::Up),
            down: held(mq::KeyCode::S, mq::KeyCode::Down),
            left: held(mq::KeyCode::A, mq::KeyCode::Left),
            right: held(mq::KeyCode::D, mq::KeyCode::Right),
        }
        .on_ground();
        // Nobody at the helm: it sails round the lake.
        let adrift = steer.x == 0.0 && steer.y == 0.0;
        let angle = boat.y.atan2(boat.x) + 0.4;
        let (to_x, to_y) = if adrift {
            (5.0 * angle.cos() - boat.x, 5.0 * angle.sin() - boat.y)
        } else {
            (steer.x, steer.y)
        };
        let step = elapsed_ms * 0.003 / to_x.hypot(to_y).max(1e-6);
        let next = GridPoint {
            x: boat.x + to_x * step,
            y: boat.y + to_y * step,
        };
        if is_water(next.x.round() as i32, next.y.round() as i32) {
            boat = next;
        }
        wake.advance(elapsed * 1000.0, Some((boat.x as f32, boat.y as f32)));
        clouds.advance(elapsed_ms);

        let camera = Camera {
            x: 0.0,
            y: 0.0,
            zoom: f64::from(mq::screen_width()) / 1200.0 * 1.3,
        };
        let screen = ScreenSize {
            width: f64::from(mq::screen_width()),
            height: f64::from(mq::screen_height()),
        };
        let camera = follow_camera(camera, GridPoint { x: 0.0, y: 0.0 }, 0.0, LIMITS, 1.0);
        let view = camera_transform(camera, screen, TILE);
        let place = |x: f64, y: f64| {
            let at = project_block(GridPoint { x, y }, f64::from(WATER), TILE);
            ScreenPoint {
                x: at.screen_x * view.scale + view.x,
                y: at.screen_y * view.scale + view.y,
            }
        };

        if let Some(scene) = &scene {
            let light = SceneLight {
                sun: mq::vec3(0.55, 0.15, 0.8),
                moon: 0.0,
                relief: 1.0,
                shade: mq::Color::new(0.2, 0.25, 0.5, 0.3),
                lamps: None,
            };
            scene.set_light(&light, (mq::screen_width(), mq::screen_height()));
            scene.set_water(&SceneWater {
                seconds: if shot.is_some() {
                    frame as f32 / 60.0
                } else {
                    mq::get_time() as f32
                },
                wake: &wake.points(),
                view: ProjectionConfig {
                    tile_width: TILE.tile_width * view.scale,
                    tile_height: TILE.tile_height * view.scale,
                    elevation_step: TILE.elevation_step.map(|step| step * view.scale),
                    origin_x: view.x,
                    origin_y: view.y,
                },
                level: f64::from(WATER),
            });
        }

        mq::clear_background(mq::Color::from_rgba(37, 52, 70, 255));
        let at = place(boat.x, boat.y);
        let row = (boat.x + boat.y).floor() as i32 - 1;
        let layout = ink_layout(at, BOAT_INK, TILE.tile_width * view.scale);
        let sailing = ReflectionSprite {
            texture: ATLAS_TEXTURE,
            frame: SAIL_BOAT,
            layout,
            feet: at,
            elevation: f64::from(WATER),
            lift: 0.0,
        };
        // Here the middle of a cell is a whole number, and not its near corner, so this starts half a cell nearer.
        let corners = ProjectionConfig {
            tile_width: TILE.tile_width * view.scale,
            tile_height: TILE.tile_height * view.scale,
            elevation_step: TILE.elevation_step.map(|step| step * view.scale),
            origin_x: view.x,
            origin_y: view.y + TILE.tile_height * view.scale / 2.0,
        };
        // From the farthest row to the nearest: the banks in front cover the water behind them.
        for depth in (-2 * WORLD..=2 * WORLD).rev() {
            let mut queue = Vec::new();
            for x in (depth - WORLD).max(-WORLD)..=(depth + WORLD).min(WORLD) {
                let y = depth - x;
                let column = column(x, y);
                if column.surface != BasicMaterial::Water || scene.is_none() {
                    let drop = |x, y| if is_water(x, y) { 1 } else { 0 };
                    draw_column(column, view, mq::WHITE, [drop(x - 1, y), drop(x, y - 1)]);
                    continue;
                }
                let corners = [(x, y), (x + 1, y), (x + 1, y + 1), (x, y + 1)];
                let world = corners.map(|(x, y)| (x as f32 - 0.5, y as f32 - 0.5));
                let quad = world.map(|(x, y)| {
                    let at = place(f64::from(x), f64::from(y));
                    (at.x, at.y)
                });
                let near = shore.corners(x, y);
                let key = DrawKey {
                    depth: -f64::from(depth),
                    layer: 0,
                };
                queue.push(SpriteDraw::water(key, quad, world, near));
                queue.push(SpriteDraw::foam(
                    DrawKey { layer: 1, ..key },
                    quad,
                    world,
                    near,
                ));
            }
            let material = scene.as_ref().map(SceneMaterial::material);
            draw_sorted(&mut atlas, material, &mut queue);
            queue.clear();
            // Only the water of this row, so that the next one covers what hangs past it.
            let water_at = |x, y| {
                (x + y == depth && is_water(x, y)).then(|| WaterCell {
                    level: f64::from(WATER),
                    elevation: f64::from(WATER),
                    shore: shore.corners(x, y),
                })
            };
            let art = (&sailing, Reflected::Standing);
            push_reflection(
                &ReflectionStyle::DEFAULT,
                water_at,
                art,
                corners,
                &mut queue,
            );
            draw_sorted(&mut atlas, material, &mut queue);
            if depth == row {
                let key = scene_key(boat.x, boat.y, f64::from(WATER), 3, TILE.tile_height);
                let mut queue = vec![SpriteDraw::whole(key, ATLAS_TEXTURE, SAIL_BOAT, layout)];
                draw_sorted(&mut atlas, material, &mut queue);
            }
        }
        let tile = (TILE.tile_width * view.scale, TILE.tile_height * view.scale);
        clouds.draw((view.x, view.y), tile, (screen.width, screen.height));

        mq::draw_text("WASD to steer the boat.", 16.0, 28.0, 24.0, mq::WHITE);
        frame += 1;
        if frame == 100
            && let Some(path) = &shot
        {
            mq::get_screen_data().export_png(path);
            return;
        }
        mq::next_frame().await;
    }
}
