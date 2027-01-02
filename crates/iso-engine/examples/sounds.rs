//! Bells on the hills and a shore you hear when you come close, with sounds made by the example itself.
//!
//! Run it with `cargo run --example sounds`. Move with WASD or the arrow keys to walk your ears around. Click the ground to
//! ring a bell there: the higher the ground the higher its note, and the farther away the quieter. Set
//! `ISO_ENGINE_SHOT=shot.png` to save a frame and quit without a sound.

use std::f64::consts::TAU;

use iso_engine::audio::{AudioConfig, Mixer, ask_for_tap, tap_arrived};
use iso_engine::camera::CAMERA_FOLLOW_HALF_LIFE_MS;
use iso_engine::macroquad::audio::load_sound_from_bytes;
use iso_engine::macroquad::prelude as mq;
use iso_engine::particles::Scatter;
use iso_engine::prelude::*;
use iso_engine::sound::{HearingConfig, RareCall, Wav, columns_between};

mod land;
use land::{LIMITS, TILE, draw_column};

/// The sounds that play once.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Shot {
    Bell,
    Cricket,
}

/// The only bed: the water on the shore.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Surf;

const RATE: u32 = 44_100;
/// How far the bells carry.
const BELLS: HearingConfig = HearingConfig {
    near: 2.0,
    far: 18.0,
};
/// How far the water does.
const WATER: HearingConfig = HearingConfig {
    near: 1.0,
    far: 9.0,
};
/// Notes that sound well in any order, from low to high ground.
const SCALE: [i32; 8] = [0, 2, 4, 7, 9, 12, 14, 16];
const CRICKETS: RareCall = RareCall {
    gap_ms: 4_000.0,
    per_minute: 20.0,
};

/// A sound of `seconds` whose wave at each second is what `wave` says, from -1 to 1.
fn sound(seconds: f64, mut wave: impl FnMut(f64) -> f64) -> Wav {
    let length = (seconds * f64::from(RATE)) as u32;
    let samples = (0..length)
        .map(|i| (wave(f64::from(i) / f64::from(RATE)) * 20_000.0) as i16)
        .collect();
    Wav {
        channels: 1,
        rate: RATE,
        samples,
    }
}

/// A bell: a note and a few above it that fade sooner.
fn bell() -> Wav {
    sound(1.6, |t| {
        [
            (1.0_f64, 0.5_f64, 2.5_f64),
            (2.76, 0.25, 5.0),
            (5.4, 0.12, 9.0),
        ]
        .iter()
        .map(|(times, loud, fade)| loud * (TAU * 330.0 * times * t).sin() * (-fade * t).exp())
        .sum()
    })
}

fn cricket() -> Wav {
    sound(0.5, |t| {
        let chirp = (TAU * 24.0 * t).sin().max(0.0) * (1.0 - t * 2.0);
        0.12 * chirp * (TAU * 4_300.0 * t).sin()
    })
}

/// Water: noise that comes and goes, soft enough to repeat without a click.
fn surf() -> Wav {
    let mut chance = Scatter::new(7);
    let mut soft = 0.0;
    sound(4.0, |t| {
        soft += (chance.range(-1.0, 1.0) - soft) * 0.08;
        let wave = (TAU * t / 8.0).sin().abs();
        soft * 1.6 * wave
    })
}

async fn load_mixer() -> Mixer<Shot, (), Surf> {
    let mut mixer = Mixer::silent(AudioConfig::DEFAULT);
    let bell = bell();
    for semitones in SCALE {
        let file = bell.raised(semitones).to_bytes();
        if let Ok(copy) = load_sound_from_bytes(&file).await {
            mixer.add_raised(Shot::Bell, semitones, copy);
        }
    }
    if let Ok(chirp) = load_sound_from_bytes(&cricket().to_bytes()).await {
        mixer.add_shot(Shot::Cricket, chirp);
    }
    if let Ok(water) = load_sound_from_bytes(&surf().to_bytes()).await {
        mixer.add_bed(Surf, water);
    }
    mixer
}

/// The cell the mouse is on, looked for from the highest ground down.
fn pointed_cell(
    land: &TerrainGenerator,
    camera: Camera,
    screen: ScreenSize,
    mouse: (f32, f32),
) -> Option<GridPoint> {
    (-4..=20).rev().find_map(|level| {
        let rise = f64::from(level) * TILE.tile_height / 2.0 * camera.zoom;
        let point = ScreenPoint {
            x: f64::from(mouse.0),
            y: f64::from(mouse.1) + rise,
        };
        let at = screen_to_ground(camera, screen, point, TILE);
        let (x, y) = (at.x.round() as i32, at.y.round() as i32);
        (land.height_at(WorldCoord { x, y }) == level).then_some(at)
    })
}

/// A bell that was rung, and how long ago.
struct Ring {
    at: GridPoint,
    level: f64,
    age_ms: f64,
}

/// A circle on the ground.
fn draw_ring(at: GridPoint, radius: f64, level: f64, view: CameraTransform, color: mq::Color) {
    let point = |turn: f64| {
        let edge = GridPoint {
            x: at.x + radius * turn.cos(),
            y: at.y + radius * turn.sin(),
        };
        let on = project_block(edge, level, TILE);
        (
            (on.screen_x * view.scale + view.x) as f32,
            (on.screen_y * view.scale + view.y) as f32,
        )
    };
    for step in 0..40 {
        let (from, to) = (
            point(f64::from(step) * TAU / 40.0),
            point(f64::from(step + 1) * TAU / 40.0),
        );
        mq::draw_line(from.0, from.1, to.0, to.1, 3.0, color);
    }
}

/// A bar that says how loud something is.
fn draw_level(name: &str, level: f64, row: f32) {
    let y = 24.0 + row * 30.0;
    mq::draw_rectangle(
        112.0,
        y,
        200.0,
        16.0,
        mq::Color::from_rgba(70, 86, 104, 255),
    );
    mq::draw_rectangle(112.0, y, 200.0 * level as f32, 16.0, mq::GOLD);
    mq::draw_text(name, 30.0, y + 14.0, 24.0, mq::WHITE);
}

fn window() -> mq::Conf {
    mq::Conf {
        window_title: "iso-engine: sounds".to_owned(),
        window_width: 1200,
        window_height: 760,
        ..Default::default()
    }
}

#[iso_engine::macroquad::main(window)]
async fn main() {
    let shot = std::env::var("ISO_ENGINE_SHOT").ok();
    let config = TerrainConfig {
        seed: 11,
        height_scale: 20.0,
        ..TerrainConfig::default()
    };
    let land = TerrainGenerator::new(config).expect("a valid landscape");
    let mut mixer = if shot.is_some() {
        Mixer::silent(AudioConfig::DEFAULT)
    } else {
        load_mixer().await
    };
    // A browser is silent until the player taps.
    ask_for_tap();
    while !tap_arrived() {
        mq::clear_background(mq::Color::from_rgba(37, 52, 70, 255));
        let (x, y) = (mq::screen_width() / 2.0 - 90.0, mq::screen_height() / 2.0);
        mq::draw_text("Tap to start", x, y, 36.0, mq::WHITE);
        mq::next_frame().await;
    }

    let mut chance = Scatter::new(2027);
    let mut ears = GridPoint { x: 10.0, y: 2.0 };
    let mut camera = Camera {
        x: ears.x,
        y: ears.y,
        zoom: 1.0,
    };
    let mut rings: Vec<Ring> = Vec::new();
    let mut since_cricket_ms = 0.0;
    let mut frame = 0;

    loop {
        let elapsed_ms = f64::from(mq::get_frame_time()) * 1000.0;
        let held = |a, b| mq::is_key_down(a) || mq::is_key_down(b);
        let walk = ScreenDirections {
            up: held(mq::KeyCode::W, mq::KeyCode::Up),
            down: held(mq::KeyCode::S, mq::KeyCode::Down),
            left: held(mq::KeyCode::A, mq::KeyCode::Left),
            right: held(mq::KeyCode::D, mq::KeyCode::Right),
        }
        .on_ground();
        ears.x += walk.x * elapsed_ms * 0.006;
        ears.y += walk.y * elapsed_ms * 0.006;
        camera = follow_camera(camera, ears, elapsed_ms, LIMITS, CAMERA_FOLLOW_HALF_LIFE_MS);
        let screen = ScreenSize {
            width: f64::from(mq::screen_width()),
            height: f64::from(mq::screen_height()),
        };
        let view = camera_transform(camera, screen, TILE);

        // Ring a bell where the player clicks; the picture of the example rings two.
        let clicked = mq::is_mouse_button_pressed(mq::MouseButton::Left);
        let mut rung: Vec<GridPoint> = clicked
            .then(|| pointed_cell(&land, camera, screen, mq::mouse_position()))
            .flatten()
            .into_iter()
            .collect();
        if shot.is_some() && frame == 0 {
            rung.extend([GridPoint { x: 17.0, y: 2.0 }, GridPoint { x: 9.0, y: 10.0 }]);
        }
        for at in rung {
            let (x, y) = (at.x.round() as i32, at.y.round() as i32);
            let level = land.height_at(WorldCoord { x, y });
            let note = SCALE[level.clamp(0, SCALE.len() as i32 - 1) as usize];
            mixer.play_raised(Shot::Bell, note, BELLS.gain_between(at, ears));
            rings.push(Ring {
                at,
                level: f64::from(level),
                age_ms: 0.0,
            });
        }

        // The water is as loud as the nearest of it, and eases there so that it never jumps.
        let around = WATER.far.ceil() as i32;
        let (ear_x, ear_y) = (ears.x.round() as i32, ears.y.round() as i32);
        let nearest = (-around..=around)
            .flat_map(|dx| (-around..=around).map(move |dy| (ear_x + dx, ear_y + dy)))
            .filter(|(x, y)| {
                land.column_at(WorldCoord { x: *x, y: *y }).surface == BasicMaterial::Water
            })
            .map(|(x, y)| {
                let water = GridPoint {
                    x: f64::from(x),
                    y: f64::from(y),
                };
                columns_between(water, ears)
            })
            .fold(f64::INFINITY, f64::min);
        mixer.ease_bed(Surf, WATER.gain(nearest), elapsed_ms);

        // Crickets live away from the water.
        since_cricket_ms += elapsed_ms;
        let inland = 1.0 - mixer.bed_level(Surf);
        if CRICKETS.is_due(inland, elapsed_ms, since_cricket_ms, chance.unit()) {
            mixer.play_at(Shot::Cricket, inland);
            since_cricket_ms = 0.0;
        }

        mq::clear_background(mq::Color::from_rgba(37, 52, 70, 255));
        let (centre_x, centre_y) = (camera.x.round() as i32, camera.y.round() as i32);
        let mut cells: Vec<(i32, i32)> = (-28..=28)
            .flat_map(|dx| (-28..=28).map(move |dy| (centre_x + dx, centre_y + dy)))
            .collect();
        cells.sort_by_key(|(x, y)| std::cmp::Reverse(x + y));
        for (x, y) in cells {
            let column = land.column_at(WorldCoord { x, y });
            let drop_to = |x, y| column.elevation - land.height_at(WorldCoord { x, y });
            draw_column(
                column,
                view,
                mq::WHITE,
                [drop_to(x - 1, y), drop_to(x, y - 1)],
            );
        }
        rings.retain_mut(|ring| {
            ring.age_ms += elapsed_ms;
            ring.age_ms < 1_600.0
        });
        for ring in &rings {
            let age = ring.age_ms / 1_600.0;
            for late in [0.0, 0.18, 0.36] {
                let grown = age + 0.25 - late;
                if grown > 0.0 {
                    let color = mq::Color::new(1.0, 0.85, 0.35, (1.0 - age) as f32 * 0.9);
                    draw_ring(ring.at, grown * 5.0, ring.level, view, color);
                }
            }
        }
        let ground = f64::from(land.height_at(WorldCoord { x: ear_x, y: ear_y }));
        draw_ring(ears, 0.45, ground, view, mq::WHITE);
        draw_ring(
            ears,
            WATER.far,
            ground,
            view,
            mq::Color::new(1.0, 1.0, 1.0, 0.35),
        );

        let back = mq::Color::from_rgba(20, 28, 38, 210);
        mq::draw_rectangle(16.0, 12.0, 312.0, 70.0, back);
        draw_level("Water", mixer.bed_level(Surf), 0.0);
        let loudest = rings
            .iter()
            .map(|ring| BELLS.gain_between(ring.at, ears) * (1.0 - ring.age_ms / 1_600.0))
            .fold(0.0, f64::max);
        draw_level("Bells", loudest, 1.0);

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
