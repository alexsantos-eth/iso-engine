use super::*;

const SIZE: (f32, f32) = (960.0, 600.0);

fn held_pan(dx: f32, dy: f32) -> LookInput {
    LookInput {
        pan: (dx, dy),
        pan_held: true,
        ..LookInput::default()
    }
}

fn run(look: &mut CameraLook, input: LookInput, frames: usize) {
    for _ in 0..frames {
        look.step(input, 16.0, SIZE);
    }
}

#[test]
fn a_new_view_is_at_rest() {
    let look = CameraLook::default();
    assert!(look.at_rest());
    assert_eq!(look.zoom(), 1.0);
}

#[test]
fn dragging_is_clamped_to_the_limit() {
    let mut look = CameraLook::default();
    run(&mut look, held_pan(500.0, -500.0), 4);
    assert_eq!(
        look.offset(SIZE),
        (
            SIZE.0 * LookConfig::DEFAULT.reach,
            -SIZE.1 * LookConfig::DEFAULT.reach
        )
    );
}

#[test]
fn release_returns_to_rest_with_an_overshoot() {
    let mut look = CameraLook::default();
    run(&mut look, held_pan(10.0, 0.0), 12);
    let held = look.offset(SIZE).0;
    assert!(held > 0.0);
    let mut crossed = false;
    for _ in 0..240 {
        look.step(LookInput::default(), 16.0, SIZE);
        crossed |= look.offset(SIZE).0 < 0.0;
    }
    assert!(crossed, "the spring should swing past the origin");
    assert!(look.at_rest());
}

#[test]
fn zoom_is_clamped_and_springs_back_with_a_bounce() {
    let mut look = CameraLook::default();
    let zoom_in = LookInput {
        zoom_factor: 1.5,
        zoom_held: true,
        ..LookInput::default()
    };
    run(&mut look, zoom_in, 10);
    assert_eq!(look.zoom(), LookConfig::DEFAULT.zoom.1);
    let mut undershot = false;
    for _ in 0..240 {
        look.step(LookInput::default(), 16.0, SIZE);
        undershot |= look.zoom() < 1.0;
    }
    assert!(undershot);
    assert!(look.at_rest());
}

#[test]
fn zooming_out_stops_at_the_minimum() {
    let mut look = CameraLook::default();
    let zoom_out = LookInput {
        zoom_factor: 0.5,
        zoom_held: true,
        ..LookInput::default()
    };
    run(&mut look, zoom_out, 10);
    assert_eq!(look.zoom(), LookConfig::DEFAULT.zoom.0);
}

impl super::CameraLook {
    fn at_rest(&self) -> bool {
        self.offset == (0.0, 0.0) && self.zoom == 1.0
    }
}

fn calm() -> LookInput {
    LookInput {
        idle: true,
        ..LookInput::default()
    }
}

fn seconds(look: &mut CameraLook, input: LookInput, secs: usize) {
    run(look, input, secs * 62);
}

#[test]
fn the_camera_holds_still_before_the_idle_delay() {
    let mut look = CameraLook::default();
    seconds(&mut look, calm(), 3);
    assert!(look.at_rest());
    assert_eq!(look.offset(SIZE), (0.0, 0.0));
    assert_eq!(look.zoom(), 1.0);
}

#[test]
fn the_camera_drifts_after_the_idle_delay_and_stays_subtle() {
    let mut look = CameraLook::default();
    let mut far = 0.0f32;
    let mut zoom_off = 0.0f32;
    seconds(&mut look, calm(), 5);
    for _ in 0..(40 * 62) {
        look.step(calm(), 16.0, SIZE);
        let (x, y) = look.offset(SIZE);
        far = far.max(x.abs()).max(y.abs());
        zoom_off = zoom_off.max((look.zoom() - 1.0).abs());
    }
    assert!(far > 1.0, "it moves: {far}");
    assert!(far <= SIZE.0 * 0.016, "and only a little: {far}");
    assert!(zoom_off > 0.001 && zoom_off <= 0.0185, "{zoom_off}");
}

#[test]
fn the_drift_starts_from_rest_without_a_jump() {
    let mut look = CameraLook::default();
    seconds(&mut look, calm(), 4);
    look.step(calm(), 16.0, SIZE);
    look.step(calm(), 16.0, SIZE);
    let (x, y) = look.offset(SIZE);
    assert!(x.abs() < 0.2 && y.abs() < 0.2, "{x} {y}");
}

#[test]
fn input_fades_the_drift_out_and_restarts_the_wait() {
    let mut look = CameraLook::default();
    seconds(&mut look, calm(), 30);
    assert!(look.offset(SIZE) != (0.0, 0.0));
    seconds(&mut look, LookInput::default(), 4);
    assert!(look.at_rest());
    assert_eq!(look.offset(SIZE), (0.0, 0.0));
    seconds(&mut look, calm(), 3);
    assert_eq!(look.offset(SIZE), (0.0, 0.0));
}

#[test]
fn the_fade_out_is_gradual() {
    let mut look = CameraLook::default();
    seconds(&mut look, calm(), 30);
    let before = look.drift_gain;
    look.step(LookInput::default(), 16.0, SIZE);
    assert!(look.drift_gain < before && look.drift_gain > before * 0.8);
}

#[test]
fn looking_around_cancels_the_wait() {
    let mut look = CameraLook::default();
    seconds(&mut look, calm(), 3);
    let drag = LookInput {
        idle: true,
        ..held_pan(1.0, 0.0)
    };
    look.step(drag, 16.0, SIZE);
    assert_eq!(look.quiet_ms, 0.0);
}

#[test]
fn the_wait_does_not_start_while_the_view_springs_back() {
    let mut look = CameraLook::default();
    run(&mut look, held_pan(10.0, 0.0), 12);
    look.step(calm(), 16.0, SIZE);
    assert_eq!(look.quiet_ms, 0.0);
}

#[test]
fn a_view_without_drift_stays_still_however_long_it_waits() {
    let mut look = CameraLook::with_config(LookConfig {
        drift: None,
        ..LookConfig::DEFAULT
    });
    seconds(&mut look, calm(), 20);
    assert!(look.at_rest());
    assert_eq!(look.offset(SIZE), (0.0, 0.0));
    assert_eq!(look.zoom(), 1.0);
}

#[test]
fn a_frame_without_time_throws_nothing() {
    let mut look = CameraLook::default();
    look.step(held_pan(10.0, 0.0), 0.0, SIZE);
    assert_eq!(look.offset(SIZE), (10.0, 0.0));
    assert_eq!(look.velocity, (0.0, 0.0));
}
