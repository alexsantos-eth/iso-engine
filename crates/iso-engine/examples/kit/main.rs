//! A small place made with the asset tools: models written in code, rendered by Blender and packed in an atlas.
//!
//! Run it with `cargo run --example kit`. Walk with WASD or the arrow keys, zoom with the wheel and hold T to make time
//! fly. `models.py`, in this folder, has the models, and `docs/ASSETS.md` says how they get here. Set
//! `ISO_ENGINE_SHOT=shot.png` to save a frame of the evening and quit.

use iso_engine::actors::{FACINGS, facing_of};
use iso_engine::assets::{AssetManifest, elevation_step, validate_manifest};
use iso_engine::blocks::{BlockArt, BlockSet};
use iso_engine::lighting::{PhaseLight, ShadowProjection, ShadowVolumes};
use iso_engine::macroquad::prelude as mq;
use iso_engine::prelude::*;
use iso_engine::presentation::PhaseGrade;
use iso_engine::world::{PlacedAtOnce, SavedEntity};

/// What the tools made. They are in the program here so that the example runs anywhere; a game loads them.
const ATLAS: &[u8] = include_bytes!("content/atlas.png");
const WALK: &[u8] = include_bytes!("content/walker_walk.png");
const MANIFEST: &str = include_str!("content/assets.json");
const VOLUMES: &[u8] = include_bytes!("content/volumes.bin");

const WALKER: &str = "/assets/walker/walk.json";
/// Width of a tile on the screen, in pixels.
const TILE: f64 = 160.0;
/// Poses of a step, and how many of them go by in a cell.
const POSES: usize = 6;
const POSES_PER_CELL: f64 = 5.0;
const HUT: &str = "/assets/thing/hut.png";
const LAMP: &str = "/assets/thing/lamp.png";
const TREE: &str = "/assets/plant/tree.png";
const ROCK: &str = "/assets/thing/rock.png";

struct Thing {
    cell: WorldCoord,
    source: &'static str,
}

impl WorldEntity for Thing {
    fn cell(&self) -> WorldCoord {
        self.cell
    }
}

/// A number that looks random and is always the same for a cell.
fn scattered(cell: WorldCoord) -> u32 {
    let mixed =
        (cell.x as u32).wrapping_mul(0x9e37_79b1) ^ (cell.y as u32).wrapping_mul(0x85eb_ca77);
    (mixed ^ (mixed >> 15)).wrapping_mul(0xc2b2_ae3d) >> 16
}

struct Place(TerrainGenerator);

impl WorldContent for Place {
    type Material = BasicMaterial;
    type Entity = Thing;
    type Task = PlacedAtOnce<Thing>;

    fn terrain(&self, grid: ChunkGrid, chunk: ChunkCoord) -> Vec<TerrainColumn> {
        self.0.generate_chunk_with(grid, chunk)
    }

    fn place(&self, _: ChunkCoord, columns: Vec<TerrainColumn>) -> Self::Task {
        let things = columns.iter().filter_map(|column| {
            let cell = column.coord;
            let source = match scattered(cell) % 40 {
                0..5 => TREE,
                5 => ROCK,
                6 | 7 => HUT,
                8 | 9 => LAMP,
                _ => return None,
            };
            (column.surface == BasicMaterial::Cover).then_some(Thing { cell, source })
        });
        let things = things.collect();
        PlacedAtOnce::new(columns, things)
    }

    fn save_entity(&self, thing: &Thing) -> SavedEntity {
        let WorldCoord { x, y } = thing.cell;
        SavedEntity {
            instance_id: format!("{x},{y}"),
            blueprint_id: thing.source.to_owned(),
            x,
            y,
            elevation: 0,
            state: serde_json::json!({}),
        }
    }

    fn restore_entity(&self, _: &SavedEntity) -> Option<Thing> {
        None
    }
}

impl Scenery for Place {
    fn source<'a>(&'a self, thing: &'a Thing) -> &'a str {
        thing.source
    }

    fn obstacle(&self, thing: &Thing, _: WorldCoord) -> Option<Obstacle> {
        let side = match thing.source {
            HUT => 0.8,
            ROCK => 0.6,
            _ => 0.25,
        };
        Some(Obstacle {
            side: Some(side),
            ..Obstacle::WALL
        })
    }

    fn shine(&self, thing: &Thing) -> Option<Shine> {
        (thing.source == LAMP).then_some(Shine::FIRE.at_height(1.0).with_light(1.6))
    }
}

/// The atlas, the sheet and the volumes, as the tools wrote them.
fn artwork() -> Artwork<BlockSet<BasicMaterial>> {
    let manifest: AssetManifest = serde_json::from_str(MANIFEST).expect("the manifest is JSON");
    validate_manifest(&manifest).expect("the manifest and the atlas agree");
    let image = |bytes| mq::Image::from_file_with_format(bytes, None).expect("the image is a PNG");
    let mut artwork = Artwork::new(&image(ATLAS), &manifest, |atlas| {
        let plain = [
            (BasicMaterial::Cover, "grass"),
            (BasicMaterial::Bare, "earth"),
            (BasicMaterial::Shore, "sand"),
            (BasicMaterial::Water, "sand"),
            (BasicMaterial::Road, "road"),
            (BasicMaterial::Stairs, "road"),
        ];
        plain
            .into_iter()
            .fold(BlockSet::new(), |set, (material, name)| {
                let block = BlockArt::find(atlas, &format!("/assets/ground/{name}.png"));
                set.with_plain(material, block.expect("the block is in the atlas"))
            })
    });
    let walk = mq::Texture2D::from_image(&image(WALK));
    artwork.atlas.add_sheets(
        vec![("content/walker_walk.png".to_owned(), walk)],
        &manifest,
    );
    artwork.with_volumes(ShadowVolumes::read(VOLUMES).expect("the volumes are readable"))
}

/// The light at an hour, from 0 to 1 of a day that begins at dawn.
fn sky(hour: f64) -> Sky {
    let (sun, stretch, tint, night) = match hour {
        0.0..0.5 => ((0.97, -0.25), 0.8, mq::WHITE, 0.0),
        0.5..0.7 => ((-0.9, 0.3), 1.6, mq::Color::new(0.70, 0.66, 0.76, 1.0), 0.7),
        _ => ((-0.5, 0.8), 0.7, mq::Color::new(0.34, 0.44, 0.76, 1.0), 1.0),
    };
    Sky {
        grade: PhaseGrade {
            tint,
            sun: mq::vec3(-sun.0 as f32, -sun.1 as f32, 1.0 / stretch as f32).normalize(),
            ..Sky::DEFAULT.grade
        },
        shadows: PhaseLight {
            shadow: ShadowProjection {
                dir_x: sun.0,
                dir_y: sun.1,
                stretch,
                alpha: 0.42,
            },
            shadow_strength: 1.0,
        },
        night,
    }
}

struct Stroll {
    walker: Walker,
    facing: usize,
    walked: f64,
    hour: f64,
    closed: bool,
    shot: Option<String>,
    frames: u32,
}

impl Game for Stroll {
    type World = Place;
    type Look = BlockSet<BasicMaterial>;

    fn input(&mut self, engine: &mut Engine<Place>, seconds: f32) {
        let held = |a, b| mq::is_key_down(a) || mq::is_key_down(b);
        self.walker.walk = ScreenDirections {
            up: held(mq::KeyCode::W, mq::KeyCode::Up),
            down: held(mq::KeyCode::S, mq::KeyCode::Down),
            left: held(mq::KeyCode::A, mq::KeyCode::Left),
            right: held(mq::KeyCode::D, mq::KeyCode::Right),
        }
        .on_ground();
        let speed = if mq::is_key_down(mq::KeyCode::T) {
            0.2
        } else {
            0.01
        };
        if self.shot.is_none() {
            self.hour = (self.hour + speed * f64::from(seconds)).fract();
        }
        let (_, wheel) = mq::mouse_wheel();
        engine.zoom_by(1.1_f64.powf(f64::from(wheel.clamp(-1.0, 1.0))));
        self.closed = mq::is_key_pressed(mq::KeyCode::Escape);
    }

    fn step(&mut self, engine: &mut Engine<Place>) {
        let before = self.walker.point();
        WalkerConfig::DEFAULT.step(&mut self.walker, &engine.land, &mut NoMoves, 1);
        let after = self.walker.point();
        let way = GridPoint {
            x: after.x - before.x,
            y: after.y - before.y,
        };
        let far = way.x.hypot(way.y);
        self.walked = if far > 1e-6 {
            self.walked + far * POSES_PER_CELL
        } else {
            0.0
        };
        self.facing = facing_of(way, FACINGS.len()).unwrap_or(self.facing);
    }

    fn actors(&self, alpha: f64) -> Vec<Actor<'_>> {
        let art = ActorArt::Pose {
            sheet: WALKER,
            facing: self.facing,
            pose: self.walked as usize % POSES,
        };
        vec![Actor::new(art, self.walker.render_position(alpha)).followed()]
    }

    fn sky(&self) -> Sky {
        sky(self.hour)
    }

    fn interface(&mut self, _: &mut Engine<Place>) {
        self.frames += 1;
        if self.frames == 60
            && let Some(path) = self.shot.take()
        {
            mq::get_screen_data().export_png(&path);
            self.closed = true;
        }
    }

    fn is_over(&self) -> bool {
        self.closed
    }
}

fn window() -> mq::Conf {
    mq::Conf {
        window_title: "iso-engine: kit".to_owned(),
        window_width: 1280,
        window_height: 720,
        ..Default::default()
    }
}

#[iso_engine::macroquad::main(window)]
async fn main() {
    let hills = TerrainGenerator::new(TerrainConfig::default()).expect("the defaults are valid");
    let config = EngineConfig {
        // A block of this artwork rises a third of the width of a tile.
        tile: ProjectionConfig {
            tile_width: TILE,
            tile_height: TILE / 2.0,
            elevation_step: Some(elevation_step(TILE)),
            origin_x: 0.0,
            origin_y: 0.0,
        },
        ..EngineConfig::DEFAULT
    };
    let mut engine = Engine::new(config, Place(hills)).expect("the steps are valid");
    let home = GridPoint { x: 0.0, y: 0.0 };
    engine.land.make_around(iso_engine::actors::column_of(home));
    let start = WalkerConfig::DEFAULT
        .body
        .find_spawn(&engine.land, home, 64);
    let start = GridPoint {
        x: start.x,
        y: start.y,
    };
    let shot = std::env::var("ISO_ENGINE_SHOT").ok();
    let game = Stroll {
        walker: WalkerConfig::DEFAULT.spawn(&engine.land, start),
        facing: FACINGS
            .iter()
            .position(|way| *way == "south-east")
            .unwrap_or(0),
        walked: 0.0,
        hour: if shot.is_some() { 0.6 } else { 0.1 },
        closed: false,
        shot,
        frames: 0,
    };
    engine.run(artwork(), game).await;
}
