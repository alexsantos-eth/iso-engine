use super::*;

#[test]
fn a_world_starts_in_the_morning_and_moves_on() {
    let mut clock = WorldClock::default();
    assert_eq!(clock.tick, 6_000);
    assert_eq!(clock.advance(500), Ok(6_500));
    assert_eq!(clock, WorldClock::new(6_500));
}

#[test]
fn an_overflow_leaves_the_clock_unchanged() {
    let mut clock = WorldClock::new(u64::MAX);
    assert_eq!(clock.advance(1), Err(ClockOverflow));
    assert_eq!(clock.tick, u64::MAX);
}

#[test]
fn the_time_reads_with_two_digits() {
    let time = ClockTime {
        day: 3,
        hour: 6,
        minute: 5,
    };
    assert_eq!(time.to_string(), "06:05");
}
