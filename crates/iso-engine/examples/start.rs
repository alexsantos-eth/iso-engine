//! How a game starts: it loads behind a bar, asks for a tap, and opens where you left it, in your language.
//!
//! Run it with `cargo run --example start`. Walk with WASD or the arrow keys and press L to change the language. Close it
//! and run it again: both are still there. Set `ISO_ENGINE_SHOT=shot.png` to save a frame of the loading screen and quit.

use iso_engine::audio::{ask_for_tap, tap_arrived};
use iso_engine::camera::CAMERA_FOLLOW_HALF_LIFE_MS;
use iso_engine::device::{Storage, device_languages};
use iso_engine::i18n::{Texts, pick_language};
use iso_engine::loading::{Progress, TipsConfig, draw_while};
use iso_engine::macroquad::prelude as mq;
use iso_engine::prelude::*;

mod land;
use land::{LIMITS, TILE, draw_column};

// A game would have these in files of their own, with `include_str!`.
const ENGLISH: &str = r#"{
    "load": {
        "tap": "Tap to start",
        "tips": { "0": "Raising the hills", "1": "Filling the lakes", "2": "Combing the grass" }
    },
    "play": {
        "welcome": "Welcome! Walk with WASD",
        "back": "Welcome back! Visits before this one: %{times}",
        "language": "L: español"
    }
}"#;
const SPANISH: &str = r#"{
    "load": {
        "tap": "Toca para empezar",
        "tips": { "0": "Levantando las colinas", "1": "Llenando los lagos", "2": "Peinando la hierba" }
    },
    "play": {
        "welcome": "¡Hola! Camina con WASD",
        "back": "¡Hola de nuevo! Visitas antes de esta: %{times}",
        "language": "L: English"
    }
}"#;

const SAVE: &str = "save.json";
/// Seconds the example pretends to load for.
const LOAD_SECONDS: f64 = 5.0;

/// What the game remembers from one day to the next.
type Saved = (f64, f64, u32, String);

/// Something slow, in place of the pictures and the sounds of a real game.
async fn slow_work() {
    let start = mq::get_time();
    while mq::get_time() - start < LOAD_SECONDS {
        mq::next_frame().await;
    }
}

fn draw_land(land: &TerrainGenerator, camera: Camera) -> CameraTransform {
    mq::clear_background(mq::Color::from_rgba(37, 52, 70, 255));
    let screen = ScreenSize {
        width: f64::from(mq::screen_width()),
        height: f64::from(mq::screen_height()),
    };
    let view = camera_transform(camera, screen, TILE);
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
    view
}

/// A line of text in the middle of the screen, `from_bottom` pixels above its edge.
fn draw_centred(text: &str, from_bottom: f32) {
    let size = mq::measure_text(text, None, 30, 1.0);
    let x = (mq::screen_width() - size.width) / 2.0;
    mq::draw_text(text, x, mq::screen_height() - from_bottom, 30.0, mq::WHITE);
}

/// The loading screen: the land in the dark, a line that changes and the bar.
fn draw_loading(land: &TerrainGenerator, camera: Camera, line: &str, full: f32) {
    draw_land(land, camera);
    let (width, height) = (mq::screen_width(), mq::screen_height());
    mq::draw_rectangle(
        0.0,
        0.0,
        width,
        height,
        mq::Color::new(0.05, 0.08, 0.12, 0.72),
    );
    let (x, y) = (width / 2.0 - 180.0, height - 70.0);
    mq::draw_rectangle(x, y, 360.0, 18.0, mq::Color::from_rgba(70, 86, 104, 255));
    mq::draw_rectangle(x, y, 360.0 * full, 18.0, mq::GOLD);
    draw_centred(line, 92.0);
}

fn window() -> mq::Conf {
    mq::Conf {
        window_title: "iso-engine: start".to_owned(),
        window_width: 1200,
        window_height: 760,
        ..Default::default()
    }
}

#[iso_engine::macroquad::main(window)]
async fn main() {
    let shot = std::env::var("ISO_ENGINE_SHOT").ok();
    let land = TerrainGenerator::new(TerrainConfig {
        seed: 11,
        height_scale: 20.0,
        ..TerrainConfig::default()
    })
    .expect("a valid landscape");
    let storage = Storage::new("saves/start-example");
    let saved: Option<Saved> = storage.read_json(SAVE);
    let (x, y, times, language) = saved.unwrap_or((10.0, 2.0, 0, String::new()));
    let mut walker = GridPoint { x, y };
    let mut camera = Camera {
        x,
        y,
        zoom: 1.0_f64.clamp(LIMITS.min_zoom, LIMITS.max_zoom),
    };

    // The language they chose, or else the one of their device.
    let mut texts = Texts::parse("en", &[("en", ENGLISH), ("es", SPANISH)]).expect("good texts");
    let asked = std::iter::once(language).chain(device_languages());
    if let Some(language) = pick_language(&["en", "es"], asked) {
        texts.set_language(language);
    }

    // Load behind a bar.
    let mut bar = Progress::default();
    let start = mq::get_time();
    draw_while(slow_work(), || {
        let seconds = mq::get_time() - start;
        let loaded = (seconds / LOAD_SECONDS) as f32;
        let full = bar.advance(loaded, mq::get_frame_time());
        let tip = format!("load.tips.{}", TipsConfig::DEFAULT.index(3, seconds));
        draw_loading(&land, camera, texts.text(&tip), full);
        if let Some(path) = shot.as_ref().filter(|_| loaded > 0.5) {
            mq::get_screen_data().export_png(path);
            std::process::exit(0);
        }
    })
    .await;

    // A browser is silent until the player taps.
    ask_for_tap();
    while !tap_arrived() {
        draw_loading(&land, camera, texts.text("load.tap"), 1.0);
        mq::next_frame().await;
    }

    let save = |walker: GridPoint, texts: &Texts| {
        let now: Saved = (walker.x, walker.y, times + 1, texts.language().to_owned());
        if let Err(error) = storage.write_json(SAVE, &now) {
            mq::error!("{}", error);
        }
    };
    save(walker, &texts);
    let mut since_save = 0.0;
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
        walker.x += walk.x * elapsed_ms * 0.006;
        walker.y += walk.y * elapsed_ms * 0.006;
        if mq::is_key_pressed(mq::KeyCode::L) {
            let other = if texts.language() == "en" { "es" } else { "en" };
            texts.set_language(other);
        }
        since_save += elapsed_ms;
        if since_save > 1_000.0 {
            save(walker, &texts);
            since_save = 0.0;
        }

        camera = follow_camera(
            camera,
            walker,
            elapsed_ms,
            LIMITS,
            CAMERA_FOLLOW_HALF_LIFE_MS,
        );
        let view = draw_land(&land, camera);
        let cell = WorldCoord {
            x: walker.x.round() as i32,
            y: walker.y.round() as i32,
        };
        let feet = project_block(walker, f64::from(land.height_at(cell)), TILE);
        let (x, y) = (
            (feet.screen_x * view.scale + view.x) as f32,
            (feet.screen_y * view.scale + view.y) as f32,
        );
        mq::draw_circle(x, y - 14.0, 12.0, mq::WHITE);

        let hello = match times {
            0 => texts.text("play.welcome").to_owned(),
            _ => texts.text_with("play.back", &[("times", &times.to_string())]),
        };
        draw_centred(&hello, 70.0);
        draw_centred(texts.text("play.language"), 36.0);
        mq::next_frame().await;
    }
}
