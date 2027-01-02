use iso_engine_core::touch::CameraGesture;
use macroquad::prelude::*;

use super::*;
use crate::gpu::{GpuSuite, check};
use crate::input::{Button, PointerLook, mouse_as_touch, read_touches};

const STICK: StickView = StickView {
    center: (100.0, 100.0),
    knob: (130.0, 100.0),
    radius: 60.0,
    knob_radius: 20.0,
    active: true,
    run: false,
    resting: false,
};

/// The colour of the screen at a pixel from the top left, over black.
async fn seen(stick: StickView, (x, y): (u32, u32)) -> Color {
    next_frame().await;
    clear_background(BLACK);
    StickStyle::DEFAULT.draw(&stick);
    let shot = get_screen_data();
    shot.get_pixel(x, u32::from(shot.height) - 1 - y)
}

async fn the_stick_is_seen_while_a_finger_is_on_it() {
    let knob = (130, 100);
    let walking = seen(STICK, knob).await;
    let base = seen(STICK, (75, 100)).await;
    assert!(walking.b > base.b && base.b > 0.05, "the knob is brighter");
    let running = seen(StickView { run: true, ..STICK }, knob).await;
    assert!(running.r > running.b + 0.3, "orange to run");
    let free = StickView {
        active: false,
        ..STICK
    };
    assert_eq!(seen(free, knob).await, BLACK);
}

async fn nobody_plays_in_an_empty_window() {
    assert!(read_touches().is_empty());
    assert_eq!(mouse_as_touch(), None);
    let button = Button::Key(KeyCode::A);
    assert!(!button.is_down() && !button.is_pressed());
    let asked = PointerLook::default().read(CameraGesture::default(), 16.0);
    assert!(!asked.pan_held && !asked.zoom_held);
}

#[test]
fn the_stick_draws() {
    GpuSuite::DEFAULT.run(
        "input::stick_style::tests::the_stick_draws",
        &[
            ("the stick is seen while a finger is on it", || {
                check(the_stick_is_seen_while_a_finger_is_on_it())
            }),
            ("nobody plays in an empty window", || {
                check(nobody_plays_in_an_empty_window())
            }),
        ],
    );
}
