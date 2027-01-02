use super::*;

const DAY: PhaseGrade = PhaseGrade::NEUTRAL;
const DAWN: PhaseGrade = PhaseGrade {
    tint: Color::new(1.0, 0.86, 0.7, 1.0),
    ..DAY
};
const SUNSET: PhaseGrade = PhaseGrade {
    tint: Color::new(1.0, 0.7, 0.45, 1.0),
    saturation: 0.78,
    ..DAY
};
const NIGHT: PhaseGrade = PhaseGrade {
    tint: Color::new(0.32, 0.42, 0.74, 1.0),
    saturation: 0.75,
    lift: Color::new(0.012, 0.018, 0.05, 1.0),
    ..DAY
};

#[test]
fn blending_endpoints_return_the_sources() {
    let dawn = DAWN;
    let night = NIGHT;
    assert_eq!(dawn.blend(night, 0.0), dawn);
    assert_eq!(dawn.blend(night, 1.0), night);
}

#[test]
fn blending_midpoint_blends_every_channel() {
    let from = PhaseGrade {
        tint: Color::new(1.0, 0.0, 0.0, 1.0),
        saturation: 1.0,
        lift: Color::new(0.0, 0.2, 0.4, 1.0),
        sun: Vec3::X,
        relief: 1.0,
        haze: Color::new(1.0, 1.0, 1.0, 0.2),
        shade: Color::new(0.0, 0.0, 0.0, 0.0),
    };
    let to = PhaseGrade {
        tint: Color::new(0.0, 1.0, 0.5, 1.0),
        saturation: 0.5,
        lift: Color::new(0.2, 0.0, 0.0, 1.0),
        sun: Vec3::Z,
        relief: 1.0,
        haze: Color::new(0.0, 0.5, 1.0, 0.4),
        shade: Color::new(0.2, 0.4, 0.6, 0.2),
    };
    let mid = from.blend(to, 0.5);
    assert!((mid.tint.r - 0.5).abs() < 1e-6);
    assert!((mid.tint.g - 0.5).abs() < 1e-6);
    assert!((mid.tint.b - 0.25).abs() < 1e-6);
    assert!((mid.saturation - 0.75).abs() < 1e-6);
    assert!((mid.lift.r - 0.1).abs() < 1e-6);
    assert!((mid.lift.g - 0.1).abs() < 1e-6);
    assert!((mid.lift.b - 0.2).abs() < 1e-6);
    assert!((mid.haze.r - 0.5).abs() < 1e-6);
    assert!((mid.haze.a - 0.3).abs() < 1e-6);
    assert!((mid.shade.b - 0.3).abs() < 1e-6);
}

#[test]
fn a_settled_transition_keeps_showing_its_grade() {
    let mut transition = GradeTransition::new(SUNSET);
    assert_eq!(transition.advance(0.016), SUNSET);
    assert_eq!(transition.advance(0.016), SUNSET);
}

#[test]
fn a_retargeted_transition_eases_into_the_new_grade() {
    let mut transition = GradeTransition::new(DAY);
    transition.set_target(NIGHT);

    let quarter = transition.advance(GradeTransition::SECONDS * 0.25);
    assert_ne!(quarter, DAY, "the first quarter already moved");
    assert_ne!(quarter, NIGHT, "but has not landed yet");

    let settled = transition.advance(GradeTransition::SECONDS);
    assert_eq!(settled, NIGHT);
    assert_eq!(transition.advance(0.016), NIGHT, "it stays landed");
}

#[test]
fn a_blend_stays_between_its_endpoints() {
    for amount in [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0] {
        let blended = DAY.blend(NIGHT, amount);
        for (from, to, channel) in [
            (DAY.tint.r, NIGHT.tint.r, blended.tint.r),
            (DAY.tint.g, NIGHT.tint.g, blended.tint.g),
            (DAY.tint.b, NIGHT.tint.b, blended.tint.b),
            (DAY.lift.r, NIGHT.lift.r, blended.lift.r),
            (DAY.lift.g, NIGHT.lift.g, blended.lift.g),
            (DAY.lift.b, NIGHT.lift.b, blended.lift.b),
            (DAY.saturation, NIGHT.saturation, blended.saturation),
        ] {
            let low = from.min(to) - 1e-6;
            let high = from.max(to) + 1e-6;
            assert!(
                (low..=high).contains(&channel),
                "channel {channel} out of [{low}, {high}]"
            );
        }
    }
}

#[test]
fn retargeting_mid_transition_continues_from_what_is_shown() {
    let mut transition = GradeTransition::new(DAY);
    transition.set_target(NIGHT);
    let mid = transition.advance(0.2);
    transition.set_target(DAWN);
    assert_eq!(
        transition.advance(0.0),
        mid,
        "the crossfade resumes from the grade on screen"
    );
}

#[test]
fn the_same_target_does_not_restart_the_crossfade() {
    let mut transition = GradeTransition::new(DAY);
    transition.set_target(NIGHT);
    transition.advance(0.3);
    transition.set_target(NIGHT);
    let resumed = transition.advance(GradeTransition::SECONDS);
    assert_eq!(resumed, NIGHT, "the clock is not rewound");
}

#[test]
fn a_crossfade_says_when_it_is_over() {
    let mut transition = GradeTransition::new(DAY);
    assert!(transition.is_settled());
    transition.set_target(NIGHT);
    transition.advance(0.3);
    assert!(!transition.is_settled());
    transition.advance(GradeTransition::SECONDS);
    assert!(transition.is_settled());
}

#[test]
fn a_negative_step_does_not_move_backwards() {
    let mut transition = GradeTransition::new(DAY);
    transition.set_target(NIGHT);
    let before = transition.advance(0.2);
    let after = transition.advance(-1.0);
    assert_eq!(after, before);
}

#[test]
fn a_game_sets_how_long_a_change_takes() {
    let mut slow = GradeTransition::with_seconds(DAY, 10.0);
    slow.set_target(NIGHT);
    assert_ne!(slow.advance(5.0), NIGHT);
    assert_eq!(slow.advance(5.0), NIGHT);
    let mut cut = GradeTransition::with_seconds(DAY, 0.0);
    cut.set_target(NIGHT);
    assert_eq!(cut.advance(0.0), NIGHT, "no crossfade at all");
}

#[test]
fn the_neutral_grade_changes_nothing() {
    assert_eq!(PhaseGrade::default(), DAY);
    assert!((DAY.luma() - 1.0).abs() < 1e-6);
    assert!((DAY.sun.length() - 1.0).abs() < 1e-3);
    assert_eq!((DAY.haze.a, DAY.shade.a), (0.0, 0.0));
}
