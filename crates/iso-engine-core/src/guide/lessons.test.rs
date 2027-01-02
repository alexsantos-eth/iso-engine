//! Tests for what a player has learnt.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Move {
    Walk,
    AirJump,
    OpenMap,
}

impl Lesson for Move {
    const ALL: &'static [Self] = &[Self::Walk, Self::AirJump, Self::OpenMap];

    fn practice_ms(self) -> f64 {
        if self == Self::Walk { 700.0 } else { 0.0 }
    }
}

#[test]
fn they_are_taught_in_order_as_they_can_be() {
    let mut lessons = Lessons::none();
    assert_eq!(lessons.next(|_| true), Some(Move::Walk));
    let later = |lesson| lesson > Move::Walk;
    assert_eq!(lessons.next(later), Some(Move::AirJump));
    for &lesson in Move::ALL {
        assert!(!lessons.is_complete());
        assert_eq!(lessons.next(|_| true), Some(lesson));
        assert!(lessons.learn(lesson));
        assert!(!lessons.learn(lesson), "twice");
    }
    assert!(lessons.is_complete());
    assert_eq!(lessons, Lessons::all());
    assert_eq!(lessons.next(|_| true), None);
}

#[test]
fn one_can_be_taught_again() {
    let mut lessons = Lessons::all();
    assert!(lessons.forget(Move::AirJump));
    assert!(!lessons.forget(Move::AirJump));
    assert_eq!(lessons.next(|_| true), Some(Move::AirJump));
}

#[test]
fn a_save_keeps_them_by_name() {
    let lessons: Lessons<Move> = [Move::OpenMap, Move::AirJump].into_iter().collect();
    let saved = serde_json::to_value(&lessons).unwrap();
    assert_eq!(saved, serde_json::json!(["air_jump", "open_map"]));
    let read: Lessons<Move> = serde_json::from_value(saved).unwrap();
    assert_eq!(read, lessons);
    assert_eq!(Lessons::<Move>::default(), Lessons::none());
}
