use super::*;

const RADIUS: f64 = 60.0;
const STICK: StickConfig = StickConfig::DEFAULT;

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn the_centred_stick_is_idle() {
    let reading = STICK.read((0.0, 0.0), RADIUS, false);

    assert_eq!(reading.walk, GridPoint { x: 0.0, y: 0.0 });
    assert_eq!(reading.magnitude, 0.0);
    assert!(!reading.run);
}

#[test]
fn a_push_inside_the_deadzone_is_idle_too() {
    let reading = STICK.read((RADIUS * STICK.deadzone * 0.5, 0.0), RADIUS, false);

    assert_eq!(reading.walk, GridPoint { x: 0.0, y: 0.0 });
    assert_eq!(reading.magnitude, 0.0);
    assert!(!reading.run);
}

#[test]
fn full_deflection_right_matches_the_keyboard() {
    let reading = STICK.read((RADIUS, 0.0), RADIUS, false);

    assert_close(reading.walk.x, std::f64::consts::FRAC_1_SQRT_2);
    assert_close(reading.walk.y, -std::f64::consts::FRAC_1_SQRT_2);
    assert_eq!(reading.magnitude, 1.0);
    assert!(reading.run);
}

#[test]
fn full_deflection_up_matches_the_keyboard() {
    let reading = STICK.read((0.0, -RADIUS), RADIUS, false);

    assert_close(reading.walk.x, std::f64::consts::FRAC_1_SQRT_2);
    assert_close(reading.walk.y, std::f64::consts::FRAC_1_SQRT_2);
    assert_eq!(reading.magnitude, 1.0);
    assert!(reading.run);
}

#[test]
fn full_deflection_down_and_left_match_the_keyboard() {
    let down = STICK.read((0.0, RADIUS), RADIUS, false);
    let left = STICK.read((-RADIUS, 0.0), RADIUS, false);

    assert_close(down.walk.x, -std::f64::consts::FRAC_1_SQRT_2);
    assert_close(down.walk.y, -std::f64::consts::FRAC_1_SQRT_2);
    assert_close(left.walk.x, -std::f64::consts::FRAC_1_SQRT_2);
    assert_close(left.walk.y, std::f64::consts::FRAC_1_SQRT_2);
}

#[test]
fn half_a_deflection_is_analog() {
    let reading = STICK.read((RADIUS * 0.5, 0.0), RADIUS, false);

    assert_eq!(reading.magnitude, 0.5);
    assert!(!reading.run);
    assert_close(reading.walk.x.hypot(reading.walk.y), 0.5);
}

#[test]
fn the_deadzone_edge_walks_but_deep_inside_does_not() {
    let below = STICK.read((RADIUS * (STICK.deadzone - 0.01), 0.0), RADIUS, false);
    let above = STICK.read((RADIUS * (STICK.deadzone + 0.01), 0.0), RADIUS, false);

    assert_eq!(below.magnitude, 0.0);
    assert!(above.magnitude > 0.0);
}

#[test]
fn pushing_past_the_edge_clamps_to_full_speed() {
    let reading = STICK.read((RADIUS * 3.0, 0.0), RADIUS, false);

    assert_eq!(reading.magnitude, 1.0);
    assert!(reading.run);
}

#[test]
fn run_kicks_in_at_the_threshold() {
    let below = STICK.read((RADIUS * (STICK.run_at - 0.01), 0.0), RADIUS, false);
    let at = STICK.read((RADIUS * STICK.run_at, 0.0), RADIUS, false);

    assert!(!below.run);
    assert!(at.run);
}

#[test]
fn a_screen_diagonal_maps_to_a_world_axis() {
    let reading = STICK.read(
        (
            RADIUS * std::f64::consts::FRAC_1_SQRT_2,
            -RADIUS * std::f64::consts::FRAC_1_SQRT_2,
        ),
        RADIUS,
        false,
    );

    assert_close(reading.walk.x, 1.0);
    assert_close(reading.walk.y, 0.0);
}

#[test]
fn the_walk_vector_never_exceeds_unit_length() {
    for dx in [-1.0, -0.5, 0.0, 0.5, 1.0] {
        for dy in [-1.0, -0.5, 0.0, 0.5, 1.0] {
            let reading = STICK.read((dx * RADIUS, dy * RADIUS), RADIUS, false);
            assert!(reading.walk.x.hypot(reading.walk.y) <= 1.0 + 1e-9);
        }
    }
}

#[test]
fn the_knob_is_clamped_to_the_base() {
    assert_eq!(clamp_offset(10.0, 0.0, RADIUS), (10.0, 0.0));

    let (x, y) = clamp_offset(RADIUS * 3.0, 0.0, RADIUS);
    assert_close(x, RADIUS);
    assert_eq!(y, 0.0);

    let (x, y) = clamp_offset(RADIUS, RADIUS, RADIUS);
    assert_close(x.hypot(y), RADIUS);
}

#[test]
fn the_speed_has_no_jump_where_running_starts() {
    let speed = |m: f64, was: bool| {
        let reading = STICK.read((RADIUS * m, 0.0), RADIUS, was);
        let full = if reading.run {
            STICK.run_speed
        } else {
            STICK.walk_speed
        };
        reading.walk.x.hypot(reading.walk.y) * full
    };
    let below = speed(STICK.run_at - 1e-6, false);
    let at = speed(STICK.run_at, false);
    assert!((at - below).abs() < 1e-4, "{below} then {at}");
    assert_close(speed(1.0, false), STICK.run_speed);
    let mut last = 0.0;
    for step in 20..=100 {
        let now = speed(f64::from(step) / 100.0, false);
        assert!(now >= last, "the speed only grows with the push");
        last = now;
    }
}

#[test]
fn a_running_stick_keeps_running_until_it_drops_well_under_the_threshold() {
    let resting = STICK.read((RADIUS * (STICK.run_at - 0.05), 0.0), RADIUS, true);
    assert!(
        resting.run,
        "a thumb resting near the threshold keeps running"
    );
    let walking = STICK.read((RADIUS * (STICK.walk_under - 0.01), 0.0), RADIUS, true);
    assert!(!walking.run);
    let fresh = STICK.read((RADIUS * (STICK.run_at - 0.05), 0.0), RADIUS, false);
    assert!(!fresh.run, "and a walking one does not start running there");
    assert_close(
        resting.walk.x.hypot(resting.walk.y) * STICK.run_speed,
        fresh.walk.x.hypot(fresh.walk.y) * STICK.walk_speed,
    );
}

#[test]
fn a_stick_without_room_or_push_is_idle() {
    let open = StickConfig {
        deadzone: 0.0,
        ..STICK
    };
    assert_eq!(STICK.read((10.0, 0.0), 0.0, true), StickReading::default());
    assert_eq!(open.read((0.0, 0.0), RADIUS, true), StickReading::default());
    assert!(open.read((1.0, 0.0), RADIUS, false).magnitude > 0.0);
}

#[test]
fn two_walks_at_once_go_no_faster_than_one() {
    let east = GridPoint { x: 1.0, y: 0.0 };
    let some = GridPoint { x: 0.25, y: 0.5 };
    assert_eq!(add_walks(east, east), east);
    assert_eq!(add_walks(some, GridPoint::default()), some);
    let both = add_walks(east, GridPoint { x: 0.0, y: 1.0 });
    assert_close(both.x.hypot(both.y), 1.0);
}
