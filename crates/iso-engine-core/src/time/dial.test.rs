use super::*;
use crate::time::DayNight;

const DAY: DayCycle<'static, DayNight> = DayCycle::DEFAULT;

#[test]
fn the_dial_follows_the_clock() {
    let dial = DayDial::at(&DAY, 6_000, DayNight::Day);
    assert_eq!(dial.hour_minute(), (6, 0));
    assert!((dial.turn() - 0.25).abs() < 1e-6);
}

#[test]
fn a_forced_phase_shows_its_middle() {
    let dial = DayDial::at(&DAY, 6_000, DayNight::Night);
    assert_eq!(dial.hour_minute(), (1, 30));
    assert_eq!(dial.phase, DayNight::Night);
}

#[test]
fn every_turn_has_its_phase() {
    assert_eq!(DAY.phase_at_turn(0.0), DayNight::Night);
    assert_eq!(DAY.phase_at_turn(0.5), DayNight::Day);
    assert_eq!(DAY.phase_at_turn(0.9), DayNight::Night);
    assert_eq!(DAY.phase_at_turn(1.5), DayNight::Day);
    assert_eq!(DAY.phase_at_turn(-0.5), DayNight::Day);
}

#[test]
fn noon_is_on_top_and_morning_on_the_left() {
    let (x, y) = dial_direction(0.5);
    assert!(x.abs() < 1e-6 && (y + 1.0).abs() < 1e-6);
    let (x, y) = dial_direction(0.25);
    assert!((x + 1.0).abs() < 1e-6 && y.abs() < 1e-6);
}
