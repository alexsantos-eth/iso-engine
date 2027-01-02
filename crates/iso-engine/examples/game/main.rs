//! A small game from beginning to end: find ten mushrooms in the forest before the night comes.
//!
//! Run it with `cargo run --example game`. Walk with WASD or the arrow keys, run with shift, jump with space and zoom
//! with the wheel. E fells the tree beside you, and its wood makes lamps: B takes one in hand and B again puts it up, Q puts
//! it away, and a row goes up behind you with B held. The keys are taught as you go. The map shows the lamps,
//! and the compass the way back to where you began. Escape closes it, and the forest is as you left it the next time.
//!
//! It also plays on its own what a file says, and keeps pictures of it: add
//! `-- --scene crates/iso-engine/examples/game/scenes/evening.json`.

use iso_engine::actors::BodyConfig;
use iso_engine::audio::{ask_for_tap, tap_arrived};
use iso_engine::creatures::FleeConfig;
use iso_engine::device::Storage;
use iso_engine::game::{Ghost, Land};
use iso_engine::grid::chunks_around;
use iso_engine::inventory::{Carried, CarriedFormat, Inventory};
use iso_engine::lighting::{PhaseLight, ShadowProjection};
use iso_engine::macroquad::prelude as mq;
use iso_engine::minimap::{Bearing, Minimap};
use iso_engine::prelude::*;
use iso_engine::presentation::PhaseGrade;
use iso_engine::world::{PlacedAtOnce, SavedEntity, parse_world_save};
use serde_json::json;

mod art;
mod building;
mod hud;
mod lessons;
mod scene;
mod sounds;
use sounds::{Found, Sounds, Waves};

const SEED: u64 = 5;
const SAVE: &str = "save.json";
/// Mushrooms to find, and minutes until the night.
const GOAL: u32 = 10;
/// What the bag holds: five mushrooms or twenty pieces of wood in each of its slots.
const MUSHROOM: &str = "mushroom";
const WOOD: &str = "wood";
const SLOTS: usize = 4;
const MINUTES: f64 = 3.0;

fn stacks(item: &str) -> Option<u32> {
    Some(if item == MUSHROOM { 5 } else { 20 })
}

/// The engine's own walker, which also climbs ledges.
const HERO: WalkerConfig = WalkerConfig {
    body: BodyConfig {
        climbs_ledges: true,
        ..BodyConfig::DEFAULT
    },
    ..WalkerConfig::DEFAULT
};

// ---- The world: where things grow, how they look and what they block.

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Tree,
    Mushroom,
    Lamp,
}

struct Plant {
    cell: WorldCoord,
    kind: Kind,
}

impl WorldEntity for Plant {
    fn cell(&self) -> WorldCoord {
        self.cell
    }
}

struct Forest(TerrainGenerator);

impl WorldContent for Forest {
    type Material = BasicMaterial;
    type Entity = Plant;
    type Task = PlacedAtOnce<Plant>;

    fn terrain(&self, grid: ChunkGrid, chunk: ChunkCoord) -> Vec<TerrainColumn> {
        self.0.generate_chunk_with(grid, chunk)
    }

    fn place(&self, _: ChunkCoord, columns: Vec<TerrainColumn>) -> Self::Task {
        let plants = columns.iter().filter_map(|column| {
            let cell = column.coord;
            if cell.x.rem_euclid(8) == 2 && cell.y.rem_euclid(7) == 5 {
                let is_dry = column.surface != BasicMaterial::Water;
                let kind = Kind::Lamp;
                return is_dry.then_some(Plant { cell, kind });
            }
            let kind = match (cell.x * 7 + cell.y * 13 + cell.x * cell.y).rem_euclid(43) {
                0..3 => Kind::Tree,
                3 if (cell.x + cell.y) % 3 == 0 => Kind::Mushroom,
                _ => return None,
            };
            (column.surface == BasicMaterial::Cover).then_some(Plant { cell, kind })
        });
        let plants = plants.collect();
        PlacedAtOnce::new(columns, plants)
    }

    fn save_entity(&self, plant: &Plant) -> SavedEntity {
        let WorldCoord { x, y } = plant.cell;
        SavedEntity {
            instance_id: format!("{x},{y}"),
            blueprint_id: self.source(plant).to_owned(),
            x,
            y,
            elevation: 0,
            state: json!({}),
        }
    }

    fn restore_entity(&self, saved: &SavedEntity) -> Option<Plant> {
        let kind = match saved.blueprint_id.as_str() {
            "/tree.png" => Kind::Tree,
            "/mushroom.png" => Kind::Mushroom,
            "/lamp.png" => Kind::Lamp,
            _ => return None,
        };
        let cell = WorldCoord {
            x: saved.x,
            y: saved.y,
        };
        Some(Plant { cell, kind })
    }
}

impl Scenery for Forest {
    fn source<'a>(&'a self, plant: &'a Plant) -> &'a str {
        match plant.kind {
            Kind::Tree => "/tree.png",
            Kind::Mushroom => "/mushroom.png",
            Kind::Lamp => "/lamp.png",
        }
    }

    fn obstacle(&self, plant: &Plant, _: WorldCoord) -> Option<Obstacle> {
        (plant.kind != Kind::Mushroom).then_some(Obstacle {
            side: Some(0.3),
            ..Obstacle::WALL
        })
    }

    fn shine(&self, plant: &Plant) -> Option<Shine> {
        (plant.kind == Kind::Lamp).then_some(Shine::FIRE.at_height(1.9).with_light(1.6))
    }
}

/// Hens, which stroll over the grass and run away from whoever runs at them.
#[derive(Clone, Copy)]
struct Hen;

impl Species for Hen {
    fn wander(&self) -> WanderConfig {
        WanderConfig {
            speed: 0.9,
            flee: Some(FleeConfig::DEFAULT),
            ..WanderConfig::DEFAULT
        }
    }

    fn body(&self) -> (f64, f64) {
        (0.3, 0.3)
    }

    fn looks(&self) -> LookRule {
        LookRule {
            tints: &[0xff_ff_ff, 0xc8_8a_60],
            scale: (1.0, 1.0),
        }
    }
}

const HENS: BirthRule = BirthRule {
    label: "hens",
    per_chunk: 6,
    chance: 0.5,
    ..BirthRule::DEFAULT
};

// ---- The light: three moments, and the engine fades from one to the next.

fn sky(of_day: f64) -> Sky {
    let (sun, stretch, tint, night) = match of_day {
        0.0..0.6 => ((0.97, -0.25), 0.8, mq::WHITE, 0.0),
        0.6..1.0 => ((-0.9, 0.3), 1.6, mq::Color::new(0.52, 0.5, 0.74, 1.0), 0.7),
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

// ---- The rules.

struct Hunt {
    hero: Walker,
    hens: Crowd<Hen>,
    carried: Carried,
    builder: building::Builder,
    school: lessons::School,
    /// Where the game began, for the compass.
    home: GridPoint,
    map: Minimap,
    /// Share of the day that has gone by. At 1 it is night.
    of_day: f64,
    closed: bool,
    sounds: Sounds,
    /// Where it is kept. A scene keeps nothing.
    storage: Option<Storage>,
    /// Whether the day stands still, as in a scene that asks for a moment of it.
    day_stands: bool,
    /// Seconds the last frame took.
    seconds: f32,
}

impl Hunt {
    /// Goes on with the game saved in `storage`, if there is one.
    fn new(engine: &mut Engine<Forest>, sounds: Sounds, storage: Option<Storage>) -> Self {
        let saved: Option<serde_json::Value> = storage.as_ref().and_then(|it| it.read_json(SAVE));
        let saved = saved.and_then(|saved| parse_world_save(&saved).ok());
        if let Some(saved) = &saved {
            engine.land.load(saved);
        }
        let carried = saved
            .as_ref()
            .and_then(|saved| {
                CarriedFormat::DEFAULT.read(&saved.systems, SLOTS, &stacks, |_| false)
            })
            .map(|restored| restored.carried)
            .unwrap_or_else(|| Carried {
                inventory: Inventory::new(SLOTS),
                ..Carried::default()
            });
        let saved = saved.map(|saved| saved.player);
        let number = |name: &str| saved.as_ref().and_then(|saved| saved[name].as_f64());
        let mut school = lessons::School::default();
        if let Some(saved) = &saved {
            let learnt = serde_json::from_value(saved["learnt"].clone());
            school.learnt = learnt.unwrap_or_default();
        }
        let at = GridPoint {
            x: number("x").unwrap_or(0.0),
            y: number("y").unwrap_or(0.0),
        };
        Self {
            hero: spawn_near(engine, at),
            hens: Crowd::default(),
            carried,
            builder: building::Builder::default(),
            school,
            home: GridPoint { x: 0.0, y: 0.0 },
            map: Minimap::default(),
            of_day: number("of_day").unwrap_or(0.0),
            closed: false,
            sounds,
            storage,
            day_stands: false,
            seconds: 0.0,
        }
    }

    /// Keeps the forest and the player. A game that was won or lost starts again the next time.
    fn save(&self, land: &mut Land<Forest>) {
        let Some(storage) = &self.storage else {
            return;
        };
        let saved = if self.is_won() || self.of_day >= 1.0 {
            storage.remove(SAVE)
        } else {
            let player = json!({
                "x": self.hero.x, "y": self.hero.y, "of_day": self.of_day,
                "learnt": self.school.learnt,
            });
            let systems = CarriedFormat::DEFAULT.write(json!({}), &self.carried);
            storage.write_json(SAVE, &land.save(player, systems))
        };
        if let Err(error) = saved {
            mq::error!("{}", error);
        }
    }

    /// What happens in a frame once it is known what the player asks for.
    fn play_frame(&mut self, engine: &mut Engine<Forest>, hands: building::Hands, seconds: f32) {
        self.seconds = seconds;
        let (land, bag) = (&mut engine.land, &mut self.carried.inventory);
        self.builder
            .play((land, &mut self.hero, bag), hands, seconds);
        // The game waits when it is decided.
        engine.time.paused = self.is_won() || self.of_day >= 1.0;
    }

    fn found(&self) -> u32 {
        self.carried.inventory.count(MUSHROOM)
    }

    fn is_won(&self) -> bool {
        self.found() >= GOAL
    }

    fn cell(&self) -> WorldCoord {
        iso_engine::actors::column_of(self.hero.point())
    }
}

/// The player, standing at `at` or at the nearest place where they fit.
fn spawn_near(engine: &mut Engine<Forest>, at: GridPoint) -> Walker {
    engine.land.make_around(iso_engine::actors::column_of(at));
    let start = HERO.body.find_spawn(&engine.land, at, 64);
    let (x, y) = (start.x, start.y);
    HERO.spawn(&engine.land, GridPoint { x, y })
}

impl Game for Hunt {
    type World = Forest;
    type Look = art::Ground;

    fn input(&mut self, engine: &mut Engine<Forest>, seconds: f32) {
        let held = |a, b| mq::is_key_down(a) || mq::is_key_down(b);
        self.hero.walk = ScreenDirections {
            up: held(mq::KeyCode::W, mq::KeyCode::Up),
            down: held(mq::KeyCode::S, mq::KeyCode::Down),
            left: held(mq::KeyCode::A, mq::KeyCode::Left),
            right: held(mq::KeyCode::D, mq::KeyCode::Right),
        }
        .on_ground();
        self.hero.running = held(mq::KeyCode::LeftShift, mq::KeyCode::RightShift);
        self.hero.jump_held = mq::is_key_down(mq::KeyCode::Space);
        if mq::is_key_pressed(mq::KeyCode::Space) {
            HERO.jump(&mut self.hero);
        }
        let bag = &self.carried.inventory;
        let chances = lessons::Chances {
            can_fell: building::tree_beside(&engine.land, &self.hero).is_some(),
            can_build: bag.covers(&building::price()),
        };
        let is_walking = self.hero.walk != GridPoint { x: 0.0, y: 0.0 };
        self.school.play(is_walking, &chances);
        let (_, wheel) = mq::mouse_wheel();
        engine.zoom_by(1.1_f64.powf(f64::from(wheel.clamp(-1.0, 1.0))));
        self.closed = mq::is_key_pressed(mq::KeyCode::Escape);
        let waves = engine.loudness_of(|column| column.surface == BasicMaterial::Water);
        self.sounds
            .ease_bed(Waves, waves * 0.6, f64::from(seconds) * 1000.0);
        self.play_frame(engine, building::Hands::read(), seconds);
    }

    fn step(&mut self, engine: &mut Engine<Forest>) {
        HERO.step(&mut self.hero, &engine.land, &mut NoMoves, 1);
        let cell = self.cell();
        let is_mushroom = |plant: &Plant| plant.kind == Kind::Mushroom;
        if engine.land.entity_at(cell).is_some_and(is_mushroom) {
            engine.land.take(cell);
            self.carried.inventory.add(MUSHROOM, 1, &stacks);
            self.sounds.play_raised(Found, self.found() as i32, 1.0);
            // A page is closed without warning, so the end is no time to save.
            self.save(&mut engine.land);
        }

        self.hens
            .sync(&chunks_around(to_chunk_coord(cell), 1), |chunk| {
                HENS.births(SEED, chunk, &engine.land, Hen, |_, column| {
                    column.surface == BasicMaterial::Cover
                })
            });
        self.hens.set_threat(self.hero.running.then_some(cell));
        self.hens.step(&engine.land, |taken| taken == cell, 1);
        if !self.day_stands {
            self.of_day += engine.time.step_ms / (MINUTES * 60_000.0);
        }
    }

    fn actors(&self, alpha: f64) -> Vec<Actor<'_>> {
        let at = self.hero.render_position(alpha);
        let hero = Actor {
            climbing: self.hero.ledge_progress(alpha).is_some(),
            // Whoever looks for something in the evening takes a light.
            shine: (self.sky().night > 0.0).then_some(Shine::FIRE.with_light(1.6)),
            ..Actor::new(ActorArt::Sprite("/hero.png"), at).followed()
        };
        let hens = self.hens.iter().map(|hen| {
            let pose = hen.render_pose(alpha);
            let at = iso_engine::actors::RenderPosition {
                x: pose.x,
                y: pose.y,
                elevation: pose.elevation,
                height: pose.height,
            };
            Actor {
                tint: mq::Color::from_hex(hen.look().tint),
                ..Actor::new(ActorArt::Sprite("/hen.png"), at)
            }
        });
        std::iter::once(hero).chain(hens).collect()
    }

    fn ghosts(&self) -> Vec<Ghost<'_>> {
        self.builder.ghost().into_iter().collect()
    }

    fn sky(&self) -> Sky {
        sky(self.of_day)
    }

    fn interface(&mut self, engine: &mut Engine<Forest>) {
        let left = ((1.0 - self.of_day).max(0.0) * MINUTES * 60.0).ceil() as u32;
        let line = if self.is_won() {
            "You found them all! Press escape to go home.".to_owned()
        } else if left == 0 {
            format!("Night fell, and you have {} of {GOAL}.", self.found())
        } else {
            let (minutes, seconds) = (left / 60, left % 60);
            format!(
                "Mushrooms: {} of {GOAL}    {minutes}:{seconds:02} until night",
                self.found()
            )
        };
        hud::line(&line);
        hud::bag(&self.carried.inventory);
        self.school.draw();

        let (here, elapsed_ms) = (self.cell(), f64::from(self.seconds) * 1000.0);
        let land = &engine.land;
        if self
            .map
            .update(here, elapsed_ms, |cell| land.column_at(cell), hud::colour)
        {
            let plants = land.entities_around(here, self.map.radius());
            let lamps = plants.filter(|plant| plant.kind == Kind::Lamp);
            self.map.set_marks(lamps.map(|lamp| (lamp.cell, ())));
        }
        let way = Bearing::between(self.hero.point(), self.home);
        hud::map(&self.map, way.filter(|way| way.distance > 2.0));
    }

    fn is_over(&self) -> bool {
        self.closed
    }
}

fn window() -> mq::Conf {
    let asked = scene::asked().and_then(|file| file.scene.window);
    let [width, height] = asked.unwrap_or([1200, 760]);
    mq::Conf {
        window_title: "iso-engine: game".to_owned(),
        window_width: width as i32,
        window_height: height as i32,
        ..Default::default()
    }
}

#[iso_engine::macroquad::main(window)]
async fn main() {
    let land = TerrainGenerator::new(TerrainConfig {
        seed: SEED,
        height_scale: 24.0,
        ..TerrainConfig::default()
    })
    .expect("a valid landscape");
    let mut config = EngineConfig::DEFAULT;
    config.lamps.max = 24;
    let mut engine = Engine::new(config, Forest(land)).expect("valid steps");

    if let Some(file) = scene::asked() {
        let hunt = Hunt::new(&mut engine, sounds::silence(), None);
        engine.run_scene(art::artwork(), hunt, &file).await;
        return;
    }
    let sounds = sounds::load(GOAL).await;
    // A browser is silent until the player taps.
    ask_for_tap();
    while !tap_arrived() {
        mq::draw_text("Tap to start", 40.0, 60.0, 40.0, mq::WHITE);
        mq::next_frame().await;
    }
    let storage = Storage::new("saves/game-example");
    let hunt = Hunt::new(&mut engine, sounds, Some(storage));
    let (mut engine, hunt) = engine.run(art::artwork(), hunt).await;
    hunt.save(&mut engine.land);
}
