use super::*;
use crate::projection::GridPoint;
use crate::touch::{StickLayoutConfig, TouchPhase};

const WIDTH: f32 = 960.0;
const HEIGHT: f32 = 600.0;
const DOWN: (f32, f32) = (300.0, 400.0);

fn radius() -> f32 {
    StickLayoutConfig::DEFAULT.at(WIDTH, HEIGHT).radius
}

fn finger(id: u64, phase: TouchPhase, dx: f32, dy: f32) -> Touch {
    Touch {
        id,
        phase,
        x: DOWN.0 + dx,
        y: DOWN.1 + dy,
    }
}

fn step(controls: &mut TouchControls, touches: &[Touch], now_ms: f64) -> TouchFrame {
    controls.update(WIDTH, HEIGHT, touches, now_ms)
}

/// A quick tap of finger `id` that starts at `at_ms`; returns the frame of its touch-down.
fn tap(controls: &mut TouchControls, id: u64, at_ms: f64) -> TouchFrame {
    let down = step(
        controls,
        &[finger(id, TouchPhase::Started, 0.0, 0.0)],
        at_ms,
    );
    step(
        controls,
        &[finger(id, TouchPhase::Ended, 0.0, 0.0)],
        at_ms + 80.0,
    );
    down
}

#[test]
fn controls_start_hidden_on_the_desktop_and_visible_on_a_coarse_pointer() {
    assert!(!TouchControls::new(false).visible());
    assert!(TouchControls::new(true).visible());
}

#[test]
fn the_first_touch_reveals_the_controls() {
    let mut controls = TouchControls::new(false);

    step(
        &mut controls,
        &[finger(1, TouchPhase::Started, 0.0, 0.0)],
        0.0,
    );

    assert!(controls.visible());
}

#[test]
fn idle_input_reports_an_idle_frame() {
    let mut controls = TouchControls::new(false);

    assert_eq!(step(&mut controls, &[], 0.0), TouchFrame::default());
}

#[test]
fn the_first_touch_puts_the_base_under_the_finger() {
    let mut controls = TouchControls::new(false);

    let frame = step(
        &mut controls,
        &[finger(1, TouchPhase::Started, 0.0, 0.0)],
        0.0,
    );
    let view = controls.view(WIDTH, HEIGHT);

    assert_eq!(frame.magnitude, 0.0);
    assert!(view.active);
    assert_eq!(view.center, DOWN);
    assert_eq!(view.knob, DOWN);
}

#[test]
fn without_a_finger_the_stick_rests_in_the_corner() {
    let controls = TouchControls::new(true);
    let view = controls.view(WIDTH, HEIGHT);

    assert!(!view.active);
    assert_eq!(
        view.center,
        StickLayoutConfig::DEFAULT.at(WIDTH, HEIGHT).rest
    );
}

#[test]
fn dragging_walks_and_releasing_stops() {
    let mut controls = TouchControls::new(false);
    step(
        &mut controls,
        &[finger(1, TouchPhase::Started, 0.0, 0.0)],
        0.0,
    );

    let half = step(
        &mut controls,
        &[finger(1, TouchPhase::Moved, radius() * 0.5, 0.0)],
        16.0,
    );
    let full = step(
        &mut controls,
        &[finger(1, TouchPhase::Moved, radius(), 0.0)],
        32.0,
    );
    step(
        &mut controls,
        &[finger(1, TouchPhase::Ended, radius(), 0.0)],
        48.0,
    );
    let released = step(&mut controls, &[], 64.0);

    assert!((half.magnitude - 0.5).abs() < 1e-6);
    assert!(!half.run);
    assert_eq!(full.magnitude, 1.0);
    assert!(full.run);
    assert_eq!(released.walk, GridPoint { x: 0.0, y: 0.0 });
    assert!(!controls.view(WIDTH, HEIGHT).active);
}

#[test]
fn releasing_the_stick_stops_the_walk_right_away() {
    let mut controls = TouchControls::new(false);
    step(
        &mut controls,
        &[finger(1, TouchPhase::Started, 0.0, 0.0)],
        0.0,
    );
    let walking = step(
        &mut controls,
        &[finger(1, TouchPhase::Moved, radius(), 0.0)],
        16.0,
    );
    assert!(walking.magnitude > 0.0);

    let released = step(
        &mut controls,
        &[finger(1, TouchPhase::Ended, radius(), 0.0)],
        32.0,
    );
    let after = step(&mut controls, &[], 48.0);

    assert_eq!(released.walk, GridPoint { x: 0.0, y: 0.0 });
    assert_eq!(after, TouchFrame::default());
    assert!(!controls.view(WIDTH, HEIGHT).active);
}

#[test]
fn holding_the_stick_still_rests() {
    let mut controls = TouchControls::new(false);
    let still = |phase| [finger(1, phase, 0.0, 0.0)];

    step(&mut controls, &still(TouchPhase::Started), 0.0);
    let early = step(
        &mut controls,
        &still(TouchPhase::Stationary),
        TouchConfig::DEFAULT.rest_ms - 1.0,
    );
    let held = step(
        &mut controls,
        &still(TouchPhase::Stationary),
        TouchConfig::DEFAULT.rest_ms,
    );
    let released = step(
        &mut controls,
        &still(TouchPhase::Ended),
        TouchConfig::DEFAULT.rest_ms + 16.0,
    );

    assert!(!early.resting);
    assert!(held.resting);
    assert!(!released.resting);
}

#[test]
fn walking_does_not_rest_until_the_stick_is_still_again() {
    let mut controls = TouchControls::new(false);
    step(
        &mut controls,
        &[finger(1, TouchPhase::Started, 0.0, 0.0)],
        0.0,
    );

    let walking = step(
        &mut controls,
        &[finger(1, TouchPhase::Moved, radius(), 0.0)],
        400.0,
    );
    let back = step(
        &mut controls,
        &[finger(1, TouchPhase::Moved, 0.0, 0.0)],
        500.0,
    );
    let rested = step(
        &mut controls,
        &[finger(1, TouchPhase::Stationary, 0.0, 0.0)],
        500.0 + TouchConfig::DEFAULT.rest_ms,
    );

    assert!(!walking.resting);
    assert!(!back.resting);
    assert!(rested.resting);
}

#[test]
fn a_single_tap_does_nothing() {
    let mut controls = TouchControls::new(false);

    let down = tap(&mut controls, 1, 0.0);

    assert!(!down.tapped);
    assert!(!down.resting);
}

#[test]
fn a_touch_while_the_stick_is_pushed_is_a_tap() {
    let mut controls = TouchControls::new(false);
    step(
        &mut controls,
        &[finger(1, TouchPhase::Started, 0.0, 0.0)],
        0.0,
    );
    let walking = step(
        &mut controls,
        &[finger(1, TouchPhase::Moved, radius(), 0.0)],
        16.0,
    );
    assert!(walking.magnitude > 0.0);

    let tap = step(
        &mut controls,
        &[
            finger(1, TouchPhase::Moved, radius(), 0.0),
            Touch {
                id: 2,
                phase: TouchPhase::Started,
                x: 30.0,
                y: 30.0,
            },
        ],
        32.0,
    );

    assert!(tap.tapped);
    assert!(tap.tap_held);
    assert_eq!(tap.magnitude, walking.magnitude);
}

#[test]
fn a_tap_is_held_while_its_finger_is_down() {
    let mut controls = TouchControls::new(false);
    step(
        &mut controls,
        &[finger(1, TouchPhase::Started, 0.0, 0.0)],
        0.0,
    );
    step(
        &mut controls,
        &[finger(1, TouchPhase::Moved, radius(), 0.0)],
        16.0,
    );

    let pressed = step(
        &mut controls,
        &[
            finger(1, TouchPhase::Moved, radius(), 0.0),
            Touch {
                id: 2,
                phase: TouchPhase::Started,
                x: 30.0,
                y: 30.0,
            },
        ],
        32.0,
    );
    assert!(pressed.tapped);
    assert!(pressed.tap_held);

    let held = step(
        &mut controls,
        &[
            finger(1, TouchPhase::Moved, radius(), 0.0),
            finger(2, TouchPhase::Stationary, 30.0, 30.0),
        ],
        48.0,
    );
    assert!(!held.tapped);
    assert!(held.tap_held);

    let released = step(
        &mut controls,
        &[
            finger(1, TouchPhase::Moved, radius(), 0.0),
            finger(2, TouchPhase::Ended, 30.0, 30.0),
        ],
        64.0,
    );
    assert!(!released.tapped);
    assert!(!released.tap_held);
}

#[test]
fn two_touches_while_moving_are_two_taps() {
    let mut controls = TouchControls::new(false);
    step(
        &mut controls,
        &[finger(1, TouchPhase::Started, 0.0, 0.0)],
        0.0,
    );
    step(
        &mut controls,
        &[finger(1, TouchPhase::Moved, radius(), 0.0)],
        16.0,
    );

    let first = step(
        &mut controls,
        &[
            finger(1, TouchPhase::Moved, radius(), 0.0),
            Touch {
                id: 2,
                phase: TouchPhase::Started,
                x: 30.0,
                y: 30.0,
            },
        ],
        32.0,
    );
    let second = step(
        &mut controls,
        &[
            finger(1, TouchPhase::Moved, radius(), 0.0),
            Touch {
                id: 3,
                phase: TouchPhase::Started,
                x: 40.0,
                y: 40.0,
            },
        ],
        48.0,
    );

    assert!(first.tapped);
    assert!(second.tapped);
}

#[test]
fn a_touch_while_the_stick_is_idle_is_no_tap() {
    let mut controls = TouchControls::new(false);
    step(
        &mut controls,
        &[finger(1, TouchPhase::Started, 0.0, 0.0)],
        0.0,
    );

    let tap = step(
        &mut controls,
        &[
            finger(1, TouchPhase::Stationary, 0.0, 0.0),
            Touch {
                id: 2,
                phase: TouchPhase::Started,
                x: 30.0,
                y: 30.0,
            },
        ],
        16.0,
    );

    assert!(!tap.tapped);
    assert!(!tap.resting);
}

#[test]
fn touches_on_an_area_of_the_interface_neither_tap_nor_place_the_stick() {
    let mut controls = TouchControls::new(false);
    controls.set_blocks(vec![ScreenRect {
        x: f64::from(WIDTH) - 60.0,
        y: 10.0,
        width: 40.0,
        height: 40.0,
    }]);
    let on_rect = (WIDTH - 40.0 - DOWN.0, 30.0 - DOWN.1);

    let down = step(
        &mut controls,
        &[finger(1, TouchPhase::Started, on_rect.0, on_rect.1)],
        0.0,
    );
    assert!(!down.tapped);
    assert!(!controls.view(WIDTH, HEIGHT).active);

    step(
        &mut controls,
        &[finger(1, TouchPhase::Started, 0.0, 0.0)],
        100.0,
    );
    step(
        &mut controls,
        &[finger(1, TouchPhase::Moved, radius(), 0.0)],
        116.0,
    );
    let tap = step(
        &mut controls,
        &[finger(2, TouchPhase::Started, on_rect.0, on_rect.1)],
        132.0,
    );
    assert!(!tap.tapped);
}

#[test]
fn a_second_finger_while_moving_taps_and_does_not_steal_the_stick() {
    let mut controls = TouchControls::new(false);
    step(
        &mut controls,
        &[finger(1, TouchPhase::Started, 0.0, 0.0)],
        0.0,
    );

    let frame = step(
        &mut controls,
        &[
            finger(1, TouchPhase::Moved, radius(), 0.0),
            Touch {
                id: 2,
                phase: TouchPhase::Started,
                x: 50.0,
                y: 50.0,
            },
        ],
        16.0,
    );

    assert!(frame.tapped);
    assert_eq!(frame.magnitude, 1.0);
    assert_eq!(controls.view(WIDTH, HEIGHT).center, DOWN);
}

#[test]
fn a_cancelled_or_missing_touch_releases_the_stick() {
    let mut controls = TouchControls::new(false);
    step(
        &mut controls,
        &[finger(1, TouchPhase::Started, radius(), 0.0)],
        0.0,
    );
    step(
        &mut controls,
        &[finger(1, TouchPhase::Cancelled, radius(), 0.0)],
        16.0,
    );
    assert!(!controls.view(WIDTH, HEIGHT).active);

    step(
        &mut controls,
        &[finger(2, TouchPhase::Started, 0.0, 0.0)],
        1000.0,
    );
    let gone = step(&mut controls, &[], 1016.0);
    assert_eq!(gone, TouchFrame::default());
    assert!(!controls.view(WIDTH, HEIGHT).active);
}

#[test]
fn the_base_stays_put_when_the_finger_passes_the_rim() {
    let mut controls = TouchControls::new(false);
    step(
        &mut controls,
        &[finger(1, TouchPhase::Started, 0.0, 0.0)],
        0.0,
    );

    let frame = step(
        &mut controls,
        &[finger(1, TouchPhase::Moved, radius() * 1.3, 0.0)],
        16.0,
    );
    let view = controls.view(WIDTH, HEIGHT);

    assert_eq!(view.center, DOWN);
    assert!((view.knob.0 - (DOWN.0 + radius())).abs() < 1e-3);
    assert_eq!(frame.magnitude, 1.0);
    assert!(frame.run);
}

#[test]
fn a_second_finger_on_an_idle_stick_takes_the_camera() {
    let mut controls = TouchControls::new(true);
    step(
        &mut controls,
        &[finger(1, TouchPhase::Started, 0.0, 0.0)],
        0.0,
    );
    let frame = step(
        &mut controls,
        &[
            finger(1, TouchPhase::Stationary, 0.0, 0.0),
            finger(2, TouchPhase::Started, 100.0, 0.0),
        ],
        16.0,
    );
    assert!(!frame.tapped);
    assert_eq!(frame.walk, GridPoint { x: 0.0, y: 0.0 });
    step(
        &mut controls,
        &[
            finger(1, TouchPhase::Stationary, 0.0, 0.0),
            finger(2, TouchPhase::Moved, 140.0, 20.0),
        ],
        32.0,
    );
    let gesture = controls.camera_gesture();
    assert!(gesture.active);
    assert_eq!(gesture.pan, (20.0, 10.0));
    assert!(gesture.pinch > 1.0);
    assert!(!controls.view(WIDTH, HEIGHT).active);
}

#[test]
fn the_camera_gesture_ends_with_a_finger() {
    let mut controls = TouchControls::new(true);
    step(
        &mut controls,
        &[
            finger(1, TouchPhase::Started, 0.0, 0.0),
            finger(2, TouchPhase::Started, 100.0, 0.0),
        ],
        0.0,
    );
    step(
        &mut controls,
        &[
            finger(1, TouchPhase::Moved, 0.0, 0.0),
            finger(2, TouchPhase::Moved, 90.0, 0.0),
        ],
        16.0,
    );
    assert!(controls.camera_gesture().active);
    step(
        &mut controls,
        &[
            finger(1, TouchPhase::Ended, 0.0, 0.0),
            finger(2, TouchPhase::Moved, 90.0, 0.0),
        ],
        32.0,
    );
    assert!(!controls.camera_gesture().active);
    let frame = step(
        &mut controls,
        &[finger(2, TouchPhase::Moved, 200.0, 0.0)],
        48.0,
    );
    assert_eq!(frame, TouchFrame::default());
}

#[test]
fn a_second_finger_still_taps_while_the_stick_is_pushed() {
    let mut controls = TouchControls::new(true);
    step(
        &mut controls,
        &[finger(1, TouchPhase::Started, 0.0, 0.0)],
        0.0,
    );
    let frame = step(
        &mut controls,
        &[
            finger(1, TouchPhase::Moved, radius(), 0.0),
            finger(2, TouchPhase::Started, 200.0, -100.0),
        ],
        16.0,
    );
    assert!(frame.tapped);
    assert!(!controls.camera_gesture().active);
}

#[test]
fn a_config_of_your_own_changes_the_rest_and_the_size() {
    let config = TouchConfig {
        rest_ms: 50.0,
        layout: StickLayoutConfig {
            radius: 90.0,
            ..StickLayoutConfig::DEFAULT
        },
        ..TouchConfig::DEFAULT
    };
    let mut controls = TouchControls::with_config(true, config);
    step(
        &mut controls,
        &[finger(1, TouchPhase::Started, 0.0, 0.0)],
        0.0,
    );
    let held = step(
        &mut controls,
        &[finger(1, TouchPhase::Stationary, 0.0, 0.0)],
        50.0,
    );
    assert!(held.resting);
    assert_eq!(controls.view(WIDTH, HEIGHT).radius, 90.0);
}
