use super::*;
use crate::actors::ground::tests::*;

#[test]
fn render_position_anchors_to_the_tick_boundaries() {
    let ground = ground_from(&["0"]);
    let mut walker = C.spawn(&ground, GridPoint { x: 0.0, y: 0.0 });
    walker.previous = WalkerPosition {
        x: 1.0,
        y: 2.0,
        elevation: 3.0,
        height: 4.0,
        velocity: GridPoint { x: 0.3, y: -0.2 },
        vertical_speed: Some(0.4),
    };
    walker.x = 2.0;
    walker.y = 3.0;
    walker.elevation = 4.0;
    walker.height = 5.0;
    walker.velocity = GridPoint { x: 0.3, y: -0.2 };
    walker.vertical_speed = Some(0.4);
    let start = walker.render_position(0.0);
    assert!((start.x - 1.0).abs() < 1e-12);
    assert!((start.y - 2.0).abs() < 1e-12);
    assert!((start.elevation - 3.0).abs() < 1e-12);
    assert!((start.height - 4.0).abs() < 1e-12);
    let end = walker.render_position(1.0);
    assert!((end.x - 2.0).abs() < 1e-12);
    assert!((end.y - 3.0).abs() < 1e-12);
    assert!((end.elevation - 4.0).abs() < 1e-12);
    assert!((end.height - 5.0).abs() < 1e-12);
}

#[test]
fn render_position_eases_in_with_the_initial_velocity() {
    let ground = ground_from(&["0"]);
    let mut walker = C.spawn(&ground, GridPoint { x: 0.0, y: 0.0 });
    walker.previous = WalkerPosition {
        x: 0.0,
        y: 0.0,
        elevation: 0.0,
        height: 0.0,
        velocity: GridPoint { x: 0.0, y: 0.0 },
        vertical_speed: None,
    };
    walker.x = 0.3;
    walker.y = 0.0;
    walker.previous.velocity = GridPoint { x: 0.0, y: 0.0 };
    walker.velocity = GridPoint { x: 0.3, y: 0.0 };
    let rp = walker.render_position(0.5);
    assert!((rp.x - 0.1125).abs() < 1e-12, "x = {}", rp.x);
}

#[test]
fn render_position_keeps_a_constant_velocity_perfectly_straight() {
    let ground = ground_from(&["0"]);
    let mut walker = C.spawn(&ground, GridPoint { x: 0.0, y: 0.0 });
    walker.previous = WalkerPosition {
        x: 1.0,
        y: 5.0,
        elevation: 0.0,
        height: 0.0,
        velocity: GridPoint { x: 0.3, y: -0.1 },
        vertical_speed: None,
    };
    walker.x = 1.3;
    walker.y = 4.9;
    walker.velocity = GridPoint { x: 0.3, y: -0.1 };
    for alpha in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let rp = walker.render_position(alpha);
        assert!((rp.x - (1.0 + 0.3 * alpha)).abs() < 1e-12);
        assert!((rp.y - (5.0 - 0.1 * alpha)).abs() < 1e-12);
    }
}

#[test]
fn render_position_reproduces_the_jump_arc_exactly() {
    let mut ground = ground_from(&["0000000000"]);
    let mut walker = C.spawn(&ground, GridPoint { x: 0.0, y: 0.0 });
    C.jump(&mut walker);
    step(&mut walker, &mut ground, 3);
    let v0 = C.jump.take_off_speed();
    let g = C.jump.gravity();
    assert!((walker.previous.height - (v0 * 2.0 - g * 2.0 * 2.0 / 2.0)).abs() < 1e-9);
    for alpha in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let rp = walker.render_position(alpha);
        let h = v0 * (2.0 + alpha) - g * (2.0 + alpha) * (2.0 + alpha) / 2.0;
        assert!(
            (rp.height - h).abs() < 1e-9,
            "alpha {alpha}: height {} vs parabola {h}",
            rp.height
        );
    }
}

#[test]
fn render_position_starts_a_takeoff_at_the_jump_speed() {
    let ground = ground_from(&["0"]);
    let mut walker = C.spawn(&ground, GridPoint { x: 0.0, y: 0.0 });
    walker.previous.height = 0.0;
    walker.previous.vertical_speed = None;
    walker.height = C.jump.take_off_speed();
    walker.vertical_speed = Some(C.jump.take_off_speed());
    let rp = walker.render_position(0.25);
    assert!(
        rp.height >= C.jump.take_off_speed() * 0.25 - 1e-9,
        "height = {}",
        rp.height
    );
}

#[test]
fn a_climb_reports_its_progress_and_treats_a_broken_alpha_as_the_end() {
    let ground = ground_from(&["000", "000"]);
    let mut walker = C.spawn(&ground, GridPoint { x: 0.0, y: 0.0 });
    let origin = GridPoint { x: 0.0, y: 0.0 };
    walker.climb = Some(Climb {
        from: origin,
        to: GridPoint { x: 1.0, y: 0.0 },
        direction: GridPoint { x: 1.0, y: 0.0 },
        feet: 0.0,
        rise: 1.0,
        ticks: 4,
        tick: 2,
        stairs: false,
    });
    let half = walker.ledge_progress(0.5).expect("a ledge climb");
    assert!((half - 0.375).abs() < 1e-9, "{half}");
    let broken = walker.ledge_progress(f64::NAN).expect("a ledge climb");
    assert!((broken - 0.5).abs() < 1e-9, "{broken}");
    assert_eq!(walker.render_position(f64::NAN).x, walker.x);
}

#[test]
fn a_pace_follows_the_speed_and_where_it_wants_to_go() {
    let mut walker = C.spawn(&ground_from(&["0"]), STILL);
    assert_eq!(C.pace(&walker), Pace::Still);
    walker.velocity = GridPoint { x: 0.1, y: 0.0 };
    assert_eq!(C.pace(&walker), Pace::Skidding, "it let go");
    walker.walk = GridPoint { x: 1.0, y: 0.0 };
    assert_eq!(C.pace(&walker), Pace::Walking);
    walker.velocity.x = C.run_step();
    assert_eq!(C.pace(&walker), Pace::Running);
    walker.walk.x = -1.0;
    assert_eq!(C.pace(&walker), Pace::Skidding, "it turned back");
}

#[test]
fn a_jump_goes_through_its_phases() {
    let mut ground = ground_from(&["000", "000", "000"]);
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.0 });
    C.jump(&mut walker);
    let mut phases = vec![walker.jump_phase(&C.jump)];
    for _ in 0..20 {
        step(&mut walker, &mut ground, 1);
        let phase = walker.jump_phase(&C.jump);
        if phases.last() != Some(&phase) {
            phases.push(phase);
        }
    }
    use JumpPhase::{Apex, Fall, Ground as Standing, Landing, Rise, Takeoff};
    assert_eq!(
        phases,
        [Standing, Takeoff, Rise, Apex, Fall, Landing, Standing]
    );
}

#[test]
fn a_climb_is_not_a_jump() {
    let mut walker = C.spawn(&ground_from(&["0"]), STILL);
    assert_eq!(walker.ledge_progress(0.5), None);
    walker.vertical_speed = Some(1.0);
    walker.climb = Some(Climb {
        from: STILL,
        to: STILL,
        direction: STILL,
        feet: 0.0,
        rise: 1.0,
        ticks: 4,
        tick: 1,
        stairs: true,
    });
    assert_eq!(walker.jump_phase(&C.jump), JumpPhase::Ground);
    assert_eq!(walker.ledge_progress(0.5), None, "stairs are walked");
}

#[test]
fn a_cancelled_jump_is_forgotten() {
    let mut walker = C.spawn(&ground_from(&["0"]), STILL);
    C.jump(&mut walker);
    assert!(walker.jump_held && walker.jump_buffer_ticks > 0);
    walker.cancel_jump();
    assert!(!walker.jump_held && walker.jump_buffer_ticks == 0);
}
