//! A campfire on a snowy night: flames, sparks and smoke, snow in the wind, and glints where you press.
//!
//! Run it with `cargo run --example sparks`. Press the left button to throw a burst of sparks and turn the wheel to come
//! closer. Set `ISO_ENGINE_SHOT=shot.png` to save a frame and quit.

use std::f64::consts::TAU;

use iso_engine::assets::{
    AssetEntry, AssetKind, AssetManifest, InkBox, MANIFEST_SCHEMA_VERSION, SpriteAnchor,
    SpriteFrame,
};
use iso_engine::macroquad::prelude as mq;
use iso_engine::particles::{
    AirPoint, BallStyle, Births, Flight, GlowShapes, Mote, Scatter, SparkStyle, Swarm, cube_draw,
    push_glow, tone,
};
use iso_engine::prelude::*;
use iso_engine::scene_order::scene_key;
use iso_engine::sprites::{SpriteAtlas, SpriteConfig, SpriteDraw, draw_sorted};
use iso_engine::wind::WindConfig;

mod land;
use land::{LIMITS, TILE, darker, draw_column};

/// Columns from the fire to the edge of the clearing.
const REACH: i32 = 6;
const LAYER: i32 = 3;
/// How much bigger than a small campfire this one is.
const SIZE: f64 = 1.4;
const FIRE: GridPoint = GridPoint { x: 0.0, y: 0.0 };

/// What is in the air.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Spark,
    Smoke,
    Snow,
    Glint,
}

impl Kind {
    /// How many are born in a second.
    const BORN: [(Self, f64); 3] = [(Self::Spark, 24.0), (Self::Smoke, 5.0), (Self::Snow, 40.0)];

    const fn flight(self) -> Flight {
        let (gravity, waver, waver_ms) = match self {
            Self::Spark => (0.0, 0.25, 90.0),
            Self::Smoke => (0.0, 0.05, 520.0),
            Self::Snow => (0.0, 0.12, 700.0),
            Self::Glint => (3.0, 0.0, 1.0),
        };
        Flight {
            gravity,
            waver: (waver, waver),
            waver_ms,
            drag: 0.0,
        }
    }
}

/// Everything that flies and what makes it come.
struct Air {
    swarm: Swarm<Kind>,
    births: [Births; 3],
    scatter: Scatter,
}

impl Air {
    fn new() -> Self {
        Self {
            swarm: Swarm::new(700),
            births: Default::default(),
            scatter: Scatter::new(2027),
        }
    }

    fn update(&mut self, elapsed_ms: f64, time_ms: f64) {
        self.swarm.advance(elapsed_ms, |mote, seconds| {
            mote.fly(&mote.kind.flight(), seconds);
        });
        for (index, (kind, rate)) in Kind::BORN.into_iter().enumerate() {
            self.births[index].owe(rate * elapsed_ms / 1000.0);
            while self.births[index].take() {
                self.throw(kind, time_ms);
            }
        }
    }

    fn throw(&mut self, kind: Kind, time_ms: f64) {
        let chance = &mut self.scatter;
        let wind = WindConfig::DEFAULT.push_at(time_ms, WindConfig::DEFAULT.strength);
        let ((x, y), height, speed, life_ms) = match kind {
            Kind::Snow => {
                let height = chance.range(2.0, 5.0);
                let fall = 0.6;
                let place = chance.in_disc((0.0, 0.0), f64::from(REACH));
                let drift = [wind.0 * 0.2, wind.1 * 0.2, -fall];
                (place, height, drift, height / fall * 1000.0)
            }
            Kind::Smoke => {
                let rise = [wind.0 * 0.15, wind.1 * 0.15, 0.9];
                let life = chance.range(2200.0, 3400.0);
                (chance.in_disc((FIRE.x, FIRE.y), 0.1), 2.0, rise, life)
            }
            _ => {
                let rise = [chance.range(-0.5, 0.5), chance.range(-0.5, 0.5), 2.2];
                let life = chance.range(700.0, 1500.0);
                (chance.in_disc((FIRE.x, FIRE.y), 0.25), 1.2, rise, life)
            }
        };
        let phase = chance.unit();
        self.swarm.throw(Mote {
            kind,
            at: AirPoint { x, y, height },
            speed,
            age_ms: 0.0,
            life_ms,
            phase,
        });
    }

    /// Throws sparks up and out of a point of the ground.
    fn burst(&mut self, at: GridPoint) {
        for _ in 0..24 {
            let chance = &mut self.scatter;
            let (angle, fling) = (chance.angle(), chance.range(0.6, 2.6));
            let up = chance.range(1.5, 4.0);
            self.swarm.throw(Mote {
                kind: Kind::Glint,
                at: AirPoint {
                    x: at.x,
                    y: at.y,
                    height: 0.1,
                },
                speed: [fling * angle.cos(), fling * angle.sin(), up],
                age_ms: 0.0,
                life_ms: chance.range(500.0, 1100.0),
                phase: chance.unit(),
            });
        }
    }

    fn collect(&self, view: ProjectionConfig, queue: &mut Vec<SpriteDraw>) {
        for mote in &self.swarm {
            // What the fire throws is drawn with the fire, wherever it drifts.
            let (x, y) = match mote.kind {
                Kind::Spark | Kind::Smoke => (FIRE.x, FIRE.y),
                _ => (mote.at.x, mote.at.y),
            };
            let key = scene_key(x, y, 0.0, LAYER, view.tile_height);
            let shown = mote.fade(300.0) as f32;
            match mote.kind {
                Kind::Spark => {
                    let tones = (tone(0xffe08a, 1.0), tone(0xffa638, 1.0));
                    SparkStyle::DEFAULT.push(key, (mote.at, 0.06), tones, shown, view, queue);
                }
                Kind::Smoke => {
                    let size = 0.15 + 0.5 * mote.spent();
                    let alpha = shown * 0.3 * (1.0 - 0.6 * mote.spent()) as f32;
                    let greys = [0xa09a9c, 0x7c787e, 0x625f68].map(|grey| tone(grey, alpha));
                    let seed = (mote.phase * 1000.0) as u32 + 1;
                    queue.push(cube_draw(key, (mote.at, size), greys, view).cloud_seeded(seed));
                }
                Kind::Snow => {
                    let whites = [0xffffff, 0xd4deee, 0xb4c2d8].map(|white| tone(white, shown));
                    queue.push(cube_draw(key, (mote.at, 0.07), whites, view).cloud());
                }
                Kind::Glint => {
                    let at = mote.at.on_screen(view);
                    let reach = 0.16 * view.tile_width * (1.0 - mote.spent());
                    let star = GlowShapes::DEFAULT.star(at, reach, mote.phase * TAU);
                    push_glow(key, star, tone(0xaef4ff, shown), queue);
                }
            }
        }
    }
}

/// Queues a flame: balls of light that get smaller and brighter as they go up.
fn push_flame(time_ms: f64, view: ProjectionConfig, queue: &mut Vec<SpriteDraw>) {
    let key = scene_key(FIRE.x, FIRE.y, 0.0, LAYER, view.tile_height);
    let wave = |rate: f64, start: f64| (time_ms / rate + start).sin();
    let balls = [
        (0.0, 0.1, 0.46, (0xf2461c, 0xd93a14)),
        (0.12 * wave(310.0, 0.6), 0.3, 0.36, (0xff8a24, 0xf0741a)),
        (-0.12 * wave(290.0, 4.4), 0.36, 0.32, (0xff8a24, 0xf0741a)),
        (0.05 * wave(240.0, 5.6), 0.66, 0.24, (0xffa030, 0xff8a24)),
        (0.04 * wave(200.0, 1.2), 0.92, 0.17, (0xffd84a, 0xf5c038)),
        (0.03 * wave(180.0, 3.1), 1.2, 0.1, (0xffeb90, 0xffd84a)),
    ];
    for (lean, height, size, (crown, body)) in balls {
        let at = AirPoint {
            x: FIRE.x + lean * SIZE,
            y: FIRE.y - lean * SIZE,
            height: height * SIZE * (1.0 + 0.08 * wave(130.0, height * 9.0)),
        };
        let tones = (tone(crown, 1.0), tone(body, 1.0));
        BallStyle::DEFAULT.push(key, (at, size * SIZE), tones, view, queue);
    }
}

/// An atlas with nothing but the white that particles are cut from.
fn white_atlas() -> SpriteAtlas {
    let frame = SpriteFrame {
        x: 0,
        y: 0,
        width: 8,
        height: 8,
    };
    let name = SpriteConfig::DEFAULT.white_patch.to_owned();
    let white = AssetEntry {
        id: name.clone(),
        kind: AssetKind::Entity,
        source: name,
        data_tiles: None,
        frame: Some(frame),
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
        atlas: "white.png".to_owned(),
        atlas_size: frame,
        entries: vec![white],
    };
    let page = mq::Texture2D::from_image(&mq::Image::gen_image_color(8, 8, mq::WHITE));
    SpriteAtlas::new(vec![page], vec![(0, 0)], Vec::new(), &manifest)
}

/// The light of the fire on a column: warm near it and blue far away.
fn light_at(cell: WorldCoord, time_ms: f64) -> mq::Color {
    let away = f64::from(cell.x - FIRE.x as i32).hypot(f64::from(cell.y - FIRE.y as i32));
    let flicker = 1.0 + 0.05 * (time_ms / 97.0).sin() + 0.03 * (time_ms / 41.0).sin();
    let fire = ((1.0 - away / 7.0).max(0.0).powi(2) * flicker) as f32;
    mq::Color::new(
        0.26 + 0.9 * fire,
        0.34 + 0.46 * fire,
        0.58 + 0.02 * fire,
        1.0,
    )
}

fn window() -> mq::Conf {
    mq::Conf {
        window_title: "iso-engine: sparks".to_owned(),
        window_width: 1200,
        window_height: 760,
        ..Default::default()
    }
}

#[iso_engine::macroquad::main(window)]
async fn main() {
    let shot = std::env::var("ISO_ENGINE_SHOT").ok();
    let mut atlas = white_atlas();
    let mut air = Air::new();
    let mut time_ms = 0.0;
    let mut zoom: f64 = 1.75;
    // Let the air fill up before the first frame.
    for _ in 0..300 {
        time_ms += 16.0;
        air.update(16.0, time_ms);
    }
    if shot.is_some() {
        air.burst(GridPoint { x: 2.0, y: -3.0 });
        for _ in 0..22 {
            air.update(16.0, time_ms);
        }
    }

    loop {
        let elapsed_ms = f64::from(mq::get_frame_time()) * 1000.0;
        time_ms += elapsed_ms;
        air.update(elapsed_ms.min(50.0), time_ms);

        let (width, height) = (mq::screen_width(), mq::screen_height());
        zoom += 0.1 * f64::from(mq::mouse_wheel().1.signum());
        zoom = zoom.clamp(LIMITS.min_zoom, LIMITS.max_zoom);
        let scale = f64::from(width) / 1200.0 * zoom;
        let camera = CameraTransform {
            x: f64::from(width) / 2.0,
            y: f64::from(height) * 0.56,
            scale,
        };
        let view = ProjectionConfig {
            tile_width: TILE.tile_width * scale,
            tile_height: TILE.tile_height * scale,
            elevation_step: TILE.elevation_step.map(|step| step * scale),
            origin_x: camera.x,
            origin_y: camera.y,
        };
        if mq::is_mouse_button_pressed(mq::MouseButton::Left) {
            let (x, y) = mq::mouse_position();
            let across = (f64::from(x) - view.origin_x) / view.tile_width;
            let up = (view.origin_y - f64::from(y)) / view.tile_height;
            air.burst(GridPoint {
                x: up + across,
                y: up - across,
            });
        }

        mq::clear_background(mq::Color::from_rgba(16, 22, 40, 255));
        for (x, y) in (-REACH..=REACH)
            .rev()
            .flat_map(|x| (-REACH..=REACH).rev().map(move |y| (x, y)))
            .filter(|(x, y)| x * x + y * y <= REACH * REACH + REACH)
        {
            let cell = WorldCoord { x, y };
            let inside = |x: i32, y: i32| x * x + y * y <= REACH * REACH + REACH;
            let edge = |x, y| if inside(x, y) { 0 } else { 2 };
            let column = TerrainColumn::new(cell, 0, BasicMaterial::Road);
            let light = light_at(cell, time_ms);
            draw_column(column, camera, light, [edge(x - 1, y), edge(x, y - 1)]);
        }
        let ember = darker(mq::Color::from_rgba(120, 62, 40, 255), 0.7);
        let foot = project_grid_point(FIRE, view);
        let radius = (0.2 * view.tile_width) as f32;
        mq::draw_ellipse(
            foot.x as f32,
            foot.y as f32,
            radius,
            radius / 2.0,
            0.0,
            ember,
        );

        let mut queue = Vec::new();
        push_flame(time_ms, view, &mut queue);
        air.collect(view, &mut queue);
        draw_sorted(&mut atlas, None, &mut queue);

        mq::draw_text(
            "Press anywhere to throw sparks",
            16.0,
            28.0,
            24.0,
            mq::WHITE,
        );
        if let Some(path) = &shot {
            mq::get_screen_data().export_png(path);
            return;
        }
        mq::next_frame().await;
    }
}
