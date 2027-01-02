//! Tests for who teaches the controls.

use super::super::lessons::tests::Move;
use super::*;

const fn nothing(_: Move) -> bool {
    false
}

const fn anything(_: Move) -> bool {
    true
}

#[test]
fn a_lesson_is_learnt_once_it_was_done_for_long_enough() {
    let (mut coach, mut lessons) = (Coach::default(), Lessons::none());
    let walks = |lesson| lesson == Move::Walk;
    let learnt = coach.update(&mut lessons, 400.0, walks, anything);
    assert!(learnt.lessons.is_empty() && !learnt.was_shown);
    assert_eq!(coach.shown(), Some((Move::Walk, 0.0)));
    coach.update(&mut lessons, 400.0, nothing, anything);
    assert_eq!(coach.shown(), Some((Move::Walk, 400.0)));
    let learnt = coach.update(&mut lessons, 400.0, walks, anything);
    assert_eq!(learnt.lessons, [Move::Walk]);
    assert!(learnt.was_shown && lessons.knows(Move::Walk));
    let again = coach.update(&mut lessons, 400.0, walks, anything);
    assert!(again.lessons.is_empty(), "it is learnt once");
}

#[test]
fn there_is_a_rest_between_two_lessons() {
    let config = CoachConfig { breath_ms: 100.0 };
    let (mut coach, mut lessons) = (Coach::new(config), Lessons::none());
    coach.update(&mut lessons, 16.0, nothing, anything);
    assert_eq!(coach.skip(&mut lessons), Some(Move::Walk));
    assert_eq!(coach.skip(&mut lessons), None);
    coach.update(&mut lessons, 60.0, nothing, anything);
    assert_eq!(coach.shown(), None);
    coach.update(&mut lessons, 60.0, nothing, anything);
    assert_eq!(coach.shown(), Some((Move::AirJump, 0.0)));
}

#[test]
fn what_is_done_before_it_is_taught_is_never_taught() {
    let (mut coach, mut lessons) = (Coach::default(), Lessons::none());
    let opens = |lesson| lesson == Move::OpenMap;
    let learnt = coach.update(&mut lessons, 16.0, opens, nothing);
    assert_eq!(learnt.lessons, [Move::OpenMap]);
    assert!(!learnt.was_shown);
    coach.update(&mut lessons, 16.0, nothing, opens);
    assert_eq!(coach.shown(), None);
}

#[test]
fn nothing_is_shown_while_the_coach_rests() {
    let (mut coach, mut lessons) = (Coach::default(), Lessons::none());
    coach.update(&mut lessons, 16.0, nothing, anything);
    coach.rest(16.0);
    assert_eq!(coach.shown(), None);
    assert!(!lessons.knows(Move::Walk));
}
