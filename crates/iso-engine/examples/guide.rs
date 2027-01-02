//! Every gesture of the guide: a cursor for who plays with their fingers, and the keys for who plays with a keyboard.
//!
//! Run it with `cargo run --example guide`. Each one plays for a while, and space goes on to the next. Press the keys on the
//! screen to see them follow you. Set `ISO_ENGINE_SHOT=shot.png` to save a frame and quit.

use iso_engine::guide::{Gesture, GuideStyle, HandConfig, KeyGesture, KeysConfig, Stage};
use iso_engine::macroquad::prelude::*;

/// Milliseconds each gesture is shown.
const TURN_MS: f64 = 6000.0;
const WALK: [KeyCode; 4] = [KeyCode::W, KeyCode::A, KeyCode::S, KeyCode::D];

/// What is taught, with the hand and with the keys. `button` is one on the screen.
fn lessons(button: Rect) -> [(&'static str, Gesture, KeyGesture<KeyCode>); 7] {
    let run = KeyCode::LeftShift;
    [
        ("Walk", Gesture::Drag { run: false }, KeyGesture::Walk(WALK)),
        (
            "Run",
            Gesture::Drag { run: true },
            KeyGesture::Run { walk: WALK, run },
        ),
        (
            "Jump",
            Gesture::Second { twice: false },
            KeyGesture::Tap(KeyCode::Space),
        ),
        (
            "Jump again in the air",
            Gesture::Second { twice: true },
            KeyGesture::Twice(KeyCode::Space),
        ),
        ("Gather", Gesture::Hold, KeyGesture::Hold(KeyCode::E)),
        ("Look around", Gesture::Look, KeyGesture::Look),
        (
            "Open the bag",
            Gesture::Tap(button),
            KeyGesture::Tap(KeyCode::I),
        ),
    ]
}

fn label(key: KeyCode) -> String {
    match key {
        KeyCode::LeftShift => "Shift".to_owned(),
        key => format!("{key:?}"),
    }
}

fn window() -> Conf {
    Conf {
        window_title: "iso-engine: guide".to_owned(),
        window_width: 960,
        window_height: 540,
        ..Default::default()
    }
}

#[iso_engine::macroquad::main(window)]
async fn main() {
    let shot = std::env::var("ISO_ENGINE_SHOT").ok();
    let (mut turn, mut age_ms) = (0, 0.0);
    if shot.is_some() {
        (turn, age_ms) = (1, 1500.0);
    }
    let style = GuideStyle::DEFAULT;
    loop {
        clear_background(Color::from_rgba(92, 132, 88, 255));
        let (wide, high) = (screen_width(), screen_height());
        let half = wide / 2.0;
        draw_rectangle(half, 0.0, half, high, Color::from_rgba(104, 116, 148, 255));

        // The left half is the screen of a phone.
        let button = Rect::new(half - 84.0, 24.0, 60.0, 60.0);
        draw_rectangle(button.x, button.y, button.w, button.h, style.edge);
        let gestures = lessons(button);
        let (name, touch, keys) = gestures[turn % gestures.len()];
        let stage = Stage {
            size: (half, high),
            finger: None,
        };
        if let Some(show) = HandConfig::DEFAULT.show(touch, age_ms, stage) {
            style.draw_hands(&show);
        }
        style.draw_note(name, (half / 2.0, high - 24.0));

        // The right half is the screen of a computer.
        let middle = half * 1.5;
        let foot = (middle, high * 0.6);
        let show = KeysConfig::DEFAULT.show(keys, age_ms, foot, label, is_key_down);
        style.draw_keys(&show);
        style.draw_note(name, (middle, high - 24.0));

        if let Some(path) = &shot {
            get_screen_data().export_png(path);
            return;
        }
        age_ms += f64::from(get_frame_time()) * 1000.0;
        if age_ms > TURN_MS || is_key_pressed(KeyCode::Space) {
            (turn, age_ms) = (turn + 1, 0.0);
        }
        next_frame().await;
    }
}
