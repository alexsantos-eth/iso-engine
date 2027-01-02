//! Trees in the hills and the shadows they throw: on the ground, down its steps, on each other and on who walks by.
//!
//! Run it with `cargo run --example shadows`. Move with WASD or the arrow keys, press space for the next hour and F to
//! fell the nearest tree. Set `ISO_ENGINE_SHOT=shot.png` to save a frame and quit.

use std::collections::{HashMap, HashSet};

use iso_engine::assets::{
    AssetEntry, AssetKind, AssetManifest, InkBox, MANIFEST_SCHEMA_VERSION, SpriteAnchor,
    SpriteFrame, SpriteLayout, ink_layout,
};
use iso_engine::camera::CAMERA_FOLLOW_HALF_LIFE_MS;
use iso_engine::lighting::{
    BoxMetrics, PhaseLight, ShadowProjection, ShadowVolume, ShadowVolumes, SilhouetteCaster,
    VolumeColumn,
};
use iso_engine::macroquad::prelude as mq;
use iso_engine::prelude::*;
use iso_engine::scene::{SceneConfig, SceneLight, SceneMaterial};
use iso_engine::scene_order::{ground_key, scene_key};
use iso_engine::shadows::{
    BakedShadowConfig, BakedShadows, ShadowWorld, SilhouetteArt, SilhouetteMasks, SilhouetteStyle,
    StandingSprite, push_silhouette_shadow, receiver_of,
};
use iso_engine::sprites::{ATLAS_TEXTURE, SpriteAtlas, SpriteConfig, SpriteDraw, draw_sorted};

#[expect(dead_code, reason = "this example draws the land from an atlas")]
mod land;
use land::{LIMITS, TILE, color, darker};

/// The engine's shadows, over small chunks.
const SHADOWS: BakedShadowConfig = BakedShadowConfig {
    grid: match ChunkGrid::new(16) {
        Ok(grid) => grid,
        Err(_) => panic!("a valid size"),
    },
    slots_across: 5,
    ..BakedShadowConfig::DEFAULT
};

/// Pixels of a block of height, where a tile is 64 pixels wide.
const BLOCK: f32 = 20.0;

/// A round part of a model: its centre in tiles and in blocks over the ground, its radius in tiles and its colour.
type Ball = ((f32, f32, f32), f32, u32);

const TREE: [Ball; 9] = [
    ((0.0, 0.0, 0.2), 0.12, 0x8a5a3c),
    ((0.0, 0.0, 0.6), 0.11, 0x8a5a3c),
    ((0.0, 0.0, 1.0), 0.11, 0x8a5a3c),
    ((0.0, 0.0, 1.4), 0.11, 0x8a5a3c),
    ((0.24, 0.0, 2.3), 0.3, 0x4f8d43),
    ((0.0, 0.24, 2.3), 0.3, 0x4f8d43),
    ((-0.22, 0.0, 2.1), 0.3, 0x5f9e4f),
    ((0.0, -0.22, 2.1), 0.3, 0x5f9e4f),
    ((0.0, 0.0, 3.1), 0.34, 0x6cae58),
];
const HERO: [Ball; 2] = [
    ((0.0, 0.0, 0.5), 0.17, 0xd9653b),
    ((0.0, 0.0, 1.2), 0.18, 0xf2c79b),
];

/// The page holds its colours in the top two thirds and its normals, at half the size, below.
const PAGE: (u16, u16) = (256, 192);
const fn frame(x: u32, width: u32, height: u32) -> SpriteFrame {
    SpriteFrame {
        x,
        y: 0,
        width,
        height,
    }
}
const WHITE: SpriteFrame = frame(0, 8, 8);
const TREE_FRAME: SpriteFrame = frame(16, 96, 112);
const HERO_FRAME: SpriteFrame = frame(128, 48, 64);
const BLOCK_FRAME: SpriteFrame = frame(184, 64, 52);

/// Where the artwork goes on a tile of 64 pixels: its feet are 16 pixels over the bottom of the frame.
fn ink(frame: SpriteFrame) -> InkBox {
    let (width, height) = (f64::from(frame.width), f64::from(frame.height));
    InkBox {
        x: -width / 128.0,
        y: (16.0 - height) / 64.0,
        width: width / 64.0,
        height: height / 64.0,
    }
}

/// Paints a model and, under it on the page, the direction each of its points faces.
fn paint(image: &mut mq::Image, frame: SpriteFrame, model: &[Ball]) {
    let feet = (
        frame.x as f32 + frame.width as f32 / 2.0,
        frame.height as f32 - 16.0,
    );
    for &((x, y, z), radius, color) in model {
        let centre = (feet.0 + (x - y) * 32.0, feet.1 - (x + y) * 16.0 - z * BLOCK);
        let radius = radius * 64.0;
        let box_of = |at: f32| (at - radius) as u32..=(at + radius) as u32;
        for (px, py) in box_of(centre.0).flat_map(|px| box_of(centre.1).map(move |py| (px, py))) {
            let across = (px as f32 - centre.0) / radius;
            let down = (py as f32 - centre.1) / radius;
            if across * across + down * down > 1.0 {
                continue;
            }
            let toward = (1.0 - across * across - down * down).sqrt();
            // The screen seen from above: right is between two walls, and up is part height and part depth.
            let normal = mq::vec3(
                0.7 * across + 0.4 * toward,
                -0.7 * across + 0.4 * toward,
                0.8 * toward - 0.6 * down,
            );
            let coded = ((normal.normalize() + 1.0) / 2.0).extend(1.0);
            image.set_pixel(px, py, mq::Color::from_hex(color));
            image.set_pixel(px / 2, 128 + py / 2, mq::Color::from_vec(coded));
        }
    }
}

/// Paints a white block: its top and the two darker sides the camera sees. All of it faces up, so that no edge shows
/// between two tops at the same level.
fn paint_block(image: &mut mq::Image) {
    let up = mq::Color::new(0.5, 0.5, 1.0, 1.0);
    for (x, y) in (0..64u32).flat_map(|x| (0..52u32).map(move |y| (x, y))) {
        let across = x as f32 + 0.5 - 32.0;
        let down = y as f32 + 0.5 - 16.0;
        // How far down the lower edge of the top is here, and the upper one over it.
        let edge = 16.0 - across.abs() / 2.0;
        image.set_pixel((BLOCK_FRAME.x + x) / 2, 128 + y / 2, up);
        // The upper edge stays half a pixel inside its cell: what is behind shows there, and not over its shadows.
        let inside = down >= 0.5 - edge && down <= edge + BLOCK;
        let light = match (down <= edge + 1.5, across < 0.0) {
            (true, _) => 1.0,
            (false, true) => 0.68,
            (false, false) => 0.82,
        };
        // What is outside keeps the colour without its opacity, or smoothing would draw a dark line around it.
        let color = mq::Color::new(light, light, light, f32::from(u8::from(inside)));
        image.set_pixel(BLOCK_FRAME.x + x, y, color);
    }
}

/// The solid shape of a model, in columns of a sixteenth of a tile.
fn volume(model: &[Ball]) -> ShadowVolume {
    const SIDE: f64 = 1.0 / 16.0;
    let mut columns = Vec::new();
    for (i, j) in (-10..10).flat_map(|i| (-10..10).map(move |j| (i, j))) {
        let (x, y) = ((f64::from(i) + 0.5) * SIDE, (f64::from(j) + 0.5) * SIDE);
        // The trunk and the crown are the two runs of height a column may have.
        let run = |balls: &[Ball]| {
            let runs = balls.iter().filter_map(|&((bx, by, bz), radius, _)| {
                let away = (x - f64::from(bx)).hypot(y - f64::from(by)) / f64::from(radius);
                let half = (1.0 - away * away).sqrt() * f64::from(radius * 64.0 / BLOCK);
                (away < 1.0).then(|| (f64::from(bz) - half, f64::from(bz) + half))
            });
            runs.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
        };
        let (trunk, crown) = model.split_at(4);
        let runs: Vec<(f64, f64)> = [run(trunk), run(crown)].into_iter().flatten().collect();
        if let Some(&first) = runs.first() {
            columns.push(VolumeColumn {
                x,
                y,
                runs: [first, runs.get(1).copied().unwrap_or(first)],
                len: runs.len() as u8,
            });
        }
    }
    ShadowVolume::new(SIDE, columns)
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
        ink: Some(ink(frame)),
        color_variants: 1,
        sway: None,
    };
    AssetManifest {
        schema_version: MANIFEST_SCHEMA_VERSION,
        atlas: "atlas.png".to_owned(),
        atlas_size: frame(0, u32::from(PAGE.0), u32::from(PAGE.1)),
        entries: vec![
            entry(SpriteConfig::DEFAULT.white_patch, WHITE),
            entry("/tree.png", TREE_FRAME),
            entry("/hero.png", HERO_FRAME),
        ],
    }
}

/// An hour of the day: where the sun is, for the shadows and for the normal maps, and the colour of its light.
struct Hour {
    shadows: PhaseLight,
    sun: mq::Vec3,
    light: mq::Color,
}

/// A sun whose shadows fall towards `(x, y)`, `stretch` tiles long for each tile of height.
fn hour((x, y): (f64, f64), stretch: f64, light: [f32; 3]) -> Hour {
    let length = x.hypot(y);
    Hour {
        shadows: PhaseLight {
            shadow: ShadowProjection {
                dir_x: x / length,
                dir_y: y / length,
                stretch,
                alpha: 0.42,
            },
            shadow_strength: 1.0,
        },
        sun: mq::vec3(-x as f32, -y as f32, length as f32 / stretch as f32).normalize(),
        light: mq::Color::new(light[0], light[1], light[2], 1.0),
    }
}

/// The chunks made so far and the trees still standing.
struct World {
    land: TerrainGenerator,
    chunks: HashMap<ChunkCoord, Vec<TerrainColumn>>,
    felled: HashSet<WorldCoord>,
}

impl World {
    fn has_tree(&self, column: &TerrainColumn) -> bool {
        let WorldCoord { x, y } = column.coord;
        column.surface == BasicMaterial::Cover
            && (x * 7 + y * 13 + x * y).rem_euclid(11) == 3
            && !self.felled.contains(&column.coord)
    }

    /// Makes the chunks in `shown` and around them, whose shadows reach into the view.
    fn load(&mut self, shown: &[ChunkCoord]) {
        for chunk in shown {
            for (dx, dy) in (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| (dx, dy))) {
                let chunk = ChunkCoord {
                    cx: chunk.cx + dx,
                    cy: chunk.cy + dy,
                };
                let land = &self.land;
                let columns = || SHADOWS.grid.columns(chunk).map(|at| land.column_at(at));
                self.chunks
                    .entry(chunk)
                    .or_insert_with(|| columns().collect());
            }
        }
    }
}

impl ShadowWorld for World {
    type Material = BasicMaterial;

    fn columns(&self, chunk: ChunkCoord) -> Option<&[TerrainColumn]> {
        self.chunks.get(&chunk).map(Vec::as_slice)
    }

    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn> {
        let columns = self.chunks.get(&SHADOWS.grid.chunk_of(cell))?;
        columns.get(SHADOWS.grid.index_of(cell)).copied()
    }

    fn standing(&self, chunk: ChunkCoord) -> impl Iterator<Item = StandingSprite<'_>> {
        let columns = self.columns(chunk).unwrap_or_default().iter();
        columns
            .filter(|column| self.has_tree(column))
            .map(|column| StandingSprite {
                source: "/tree.png",
                cell: column.coord,
                footprint: Footprint::default(),
                elevation: f64::from(column.elevation),
            })
    }
}

fn window() -> mq::Conf {
    mq::Conf {
        window_title: "iso-engine: shadows".to_owned(),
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
        height_scale: 20.0,
        ..TerrainConfig::default()
    })
    .expect("a valid landscape");
    let mut world = World {
        land,
        chunks: HashMap::new(),
        felled: HashSet::new(),
    };

    let mut image = mq::Image::gen_image_color(PAGE.0, PAGE.1, mq::BLANK);
    for (x, y) in (0..8).flat_map(|x| (0..8).map(move |y| (x, y))) {
        image.set_pixel(x, y, mq::WHITE);
    }
    paint(&mut image, TREE_FRAME, &TREE);
    paint(&mut image, HERO_FRAME, &HERO);
    paint_block(&mut image);
    let manifest = manifest();
    let page = mq::Texture2D::from_image(&image);
    let mut atlas = SpriteAtlas::new(vec![page], vec![(0, 0)], Vec::new(), &manifest);

    let hours = [
        hour((1.0, -0.25), 1.3, [1.0, 0.95, 0.88]),
        hour((0.9, 0.5), 1.0, [1.0, 1.0, 1.0]),
        hour((-0.3, 1.0), 0.7, [1.0, 1.0, 1.0]),
        hour((-1.0, 0.1), 1.6, [1.0, 0.84, 0.72]),
    ];
    let mut now = 0;
    let volumes = ShadowVolumes::new([("/tree.png".to_owned(), volume(&TREE))]);
    let metrics = BoxMetrics {
        tile_width: TILE.tile_width,
        box_height: f64::from(BLOCK),
    };
    let masks = SilhouetteMasks::new(&image, &manifest);
    let mut shadows =
        BakedShadows::with_config(SHADOWS, masks, volumes, metrics, hours[now].shadows);
    let scene = match SceneMaterial::load(SceneConfig::DEFAULT, shadows.texture()) {
        Ok(scene) => Some(scene),
        Err(error) => {
            mq::warn!("there will be no shadows: {}", error);
            None
        }
    };

    let mut hero = GridPoint { x: 1.0, y: 0.0 };
    let mut camera = Camera {
        x: 0.0,
        y: 0.0,
        zoom: 1.5,
    };
    let mut frame = 0;

    loop {
        let elapsed = mq::get_frame_time();
        let elapsed_ms = f64::from(elapsed) * 1000.0;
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
        // Shadows measure cells from their corner, and this landscape from their middle: half a tile of difference.
        let projection = ProjectionConfig {
            tile_width: TILE.tile_width * view.scale,
            tile_height: TILE.tile_height * view.scale,
            elevation_step: Some(f64::from(BLOCK) * view.scale),
            origin_x: view.x,
            origin_y: view.y + TILE.tile_height * view.scale / 2.0,
        };
        let middle = WorldCoord {
            x: camera.x.round() as i32,
            y: camera.y.round() as i32,
        };
        let shown = SHADOWS.grid.chunks_in(WorldRect {
            min_x: middle.x - 18,
            min_y: middle.y - 18,
            max_x: middle.x + 18,
            max_y: middle.y + 18,
        });
        world.load(&shown);

        if mq::is_key_pressed(mq::KeyCode::Space) {
            now = (now + 1) % hours.len();
            shadows.set_light(hours[now].shadows);
        }
        if mq::is_key_pressed(mq::KeyCode::F) {
            let away = |at: WorldCoord| {
                let (dx, dy) = (f64::from(at.x) - hero.x, f64::from(at.y) - hero.y);
                dx.hypot(dy)
            };
            let trees = shown.iter().flat_map(|chunk| world.standing(*chunk));
            let nearest = trees
                .map(|tree| tree.cell)
                .min_by(|a, b| away(*a).total_cmp(&away(*b)));
            if let Some(cell) = nearest {
                world.felled.insert(cell);
                shadows.erase(
                    &world,
                    WorldRect {
                        min_x: cell.x - 5,
                        min_y: cell.y - 5,
                        max_x: cell.x + 5,
                        max_y: cell.y + 5,
                    },
                );
            }
        }
        shadows.update(&world, &shown, elapsed);

        mq::clear_background(mq::Color::from_rgba(37, 52, 70, 255));
        let hour = &hours[now];
        let mut queue = Vec::new();
        for chunk in &shown {
            let columns = world.columns(*chunk).unwrap_or_default();
            // The ground goes in the same queue as its shadows, so that what is in front hides those behind it.
            for column in columns {
                queue_column(&world.land, *column, hour.light, projection, &mut queue);
            }
            shadows.collect_ground(*chunk, columns, projection, &mut queue);
            shadows.collect_faces(*chunk, projection, &mut queue);
            for tree in world.standing(*chunk) {
                let (x, y) = (f64::from(tree.cell.x) + 0.5, f64::from(tree.cell.y) + 0.5);
                let (_, layout) = stand((x, y), tree.elevation, ink(TREE_FRAME), projection);
                let key = scene_key(x, y, tree.elevation, 3, projection.tile_height);
                queue.push(match shadows.shade_on(*chunk, tree.cell) {
                    Some(shade) => {
                        SpriteDraw::shaded(key, ATLAS_TEXTURE, TREE_FRAME, layout, shade)
                    }
                    None => SpriteDraw::whole(key, ATLAS_TEXTURE, TREE_FRAME, layout),
                });
            }
        }

        let foot = (hero.x + 0.5, hero.y + 0.5);
        let cell = WorldCoord {
            x: foot.0.floor() as i32,
            y: foot.1.floor() as i32,
        };
        let elevation = f64::from(world.land.height_at(cell));
        let (feet, layout) = stand(foot, elevation, ink(HERO_FRAME), projection);
        let (right, bottom) = (layout.x + layout.width, layout.y + layout.height);
        let caster = SilhouetteCaster {
            quad: [
                (layout.x, layout.y),
                (right, layout.y),
                (right, bottom),
                (layout.x, bottom),
            ],
            feet: (feet.x, feet.y),
            foot,
            elevation,
        };
        let art = SilhouetteArt {
            texture: ATLAS_TEXTURE,
            frame: HERO_FRAME,
        };
        push_silhouette_shadow(
            &SilhouetteStyle::DEFAULT,
            (&world, hour.shadows, Some(&shadows)),
            (art, &caster),
            projection,
            &mut queue,
        );
        let key = scene_key(foot.0, foot.1, elevation, 3, projection.tile_height);
        let receiver = receiver_of(layout, feet, foot, elevation);
        queue.push(match shadows.shade_moving(&world, &receiver) {
            Some(shade) => SpriteDraw::shaded(key, ATLAS_TEXTURE, HERO_FRAME, layout, shade),
            None => SpriteDraw::whole(key, ATLAS_TEXTURE, HERO_FRAME, layout),
        });

        if let Some(scene) = &scene {
            let light = SceneLight {
                sun: hour.sun,
                moon: 0.0,
                relief: 1.0,
                shade: mq::Color::new(0.1, 0.14, 0.34, 0.3),
                lamps: None,
            };
            scene.set_light(&light, (mq::screen_width(), mq::screen_height()));
        }
        draw_sorted(
            &mut atlas,
            scene.as_ref().map(SceneMaterial::material),
            &mut queue,
        );

        mq::draw_text(
            "WASD to walk, space for the next hour, F to fell a tree.",
            16.0,
            28.0,
            24.0,
            mq::WHITE,
        );
        frame += 1;
        if frame > 30
            && shadows.settled(&world, &shown)
            && let Some(path) = &shot
        {
            mq::get_screen_data().export_png(path);
            return;
        }
        mq::next_frame().await;
    }
}

/// Queues the blocks of a column that show over the ground in front of it.
fn queue_column(
    land: &TerrainGenerator,
    column: TerrainColumn,
    light: mq::Color,
    projection: ProjectionConfig,
    queue: &mut Vec<SpriteDraw>,
) {
    /// Where a block goes around the middle of its top.
    const BLOCK_INK: InkBox = InkBox {
        x: -0.5,
        y: -0.25,
        width: 1.0,
        height: 0.8125,
    };
    let WorldCoord { x, y } = column.coord;
    let level = |x, y| land.height_at(WorldCoord { x, y });
    let floor = level(x - 1, y)
        .min(level(x, y - 1))
        .min(level(x - 1, y - 1));
    let tile = 1.0 - 0.03 * ((x + y) & 1) as f32;
    let own = darker(color(column.surface), tile);
    let tint = mq::Color::new(own.r * light.r, own.g * light.g, own.b * light.b, 1.0);
    let at = (f64::from(x) + 0.5, f64::from(y) + 0.5);
    for height in floor.min(column.elevation - 1) + 1..=column.elevation {
        let height = f64::from(height);
        let (_, layout) = stand(at, height, BLOCK_INK, projection);
        let key = ground_key(at.0, at.1, height, 0, projection.tile_height);
        let draw = SpriteDraw::tinted(key, ATLAS_TEXTURE, BLOCK_FRAME, layout, tint);
        queue.push(draw.on_surface(f64::from(column.elevation)));
    }
}

/// Where something stands on the screen, and the place its artwork takes.
fn stand(
    (x, y): (f64, f64),
    elevation: f64,
    ink: InkBox,
    projection: ProjectionConfig,
) -> (ScreenPoint, SpriteLayout) {
    let at = project_block(GridPoint { x, y }, elevation, projection);
    let feet = ScreenPoint {
        x: at.screen_x,
        y: at.screen_y,
    };
    (feet, ink_layout(feet, ink, projection.tile_width))
}
