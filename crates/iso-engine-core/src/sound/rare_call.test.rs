use super::*;
use crate::random::RandomStream;

#[test]
fn it_waits_for_its_gap_and_for_its_chance() {
    let call = RareCall::DEFAULT;
    assert!(!call.is_due(1.0, 16.0, call.gap_ms / 2.0, 0.0), "too soon");
    assert!(
        !call.is_due(0.0, 16.0, call.gap_ms * 2.0, 0.0),
        "nobody there"
    );
    assert!(call.is_due(1.0, 16.0, call.gap_ms, 0.0));
    assert!(!call.is_due(1.0, 16.0, call.gap_ms, 0.5), "a rare roll");
}

#[test]
fn calls_come_about_as_often_as_asked() {
    let call = RareCall {
        gap_ms: 40_000.0,
        per_minute: 1.5,
    };
    let mut random = RandomStream::new(5);
    let (mut since, mut calls) = (0.0, 0);
    for _ in 0..(60 * 60_000 / 16) {
        since += 16.0;
        if call.is_due(1.0, 16.0, since, random.roll()) {
            (since, calls) = (0.0, calls + 1);
        }
    }
    let seconds_apart = 3600.0 / f64::from(calls);
    assert!((60.0..=100.0).contains(&seconds_apart), "{seconds_apart} s");
}
