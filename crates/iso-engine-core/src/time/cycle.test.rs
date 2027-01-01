use super::*;

/// A day of three phases, one of which crosses midnight and passes fast.
const PHASES: [DayPhase<&str>; 3] = [
    DayPhase {
        phase: "morning",
        ticks: 300,
        minutes: 360,
    },
    DayPhase {
        phase: "evening",
        ticks: 600,
        minutes: 600,
    },
    DayPhase {
        phase: "night",
        ticks: 100,
        minutes: 480,
    },
];

fn cycle() -> DayCycle<'static, &'static str> {
    DayCycle::new(&PHASES, 250, 6 * 60).expect("the phases make a day")
}

#[test]
fn phases_follow_each_other_for_as_long_as_they_say() {
    let day = cycle();
    assert_eq!(day.ticks_per_day(), 1_000);
    assert_eq!(day.phases().len(), 3);
    for (tick, phase) in [
        (0, "evening"),
        (149, "evening"),
        (150, "night"),
        (249, "night"),
        (250, "morning"),
        (549, "morning"),
        (550, "evening"),
        (1_149, "evening"),
        (1_150, "night"),
    ] {
        assert_eq!(day.phase_at(tick), phase, "tick {tick}");
    }
}

#[test]
fn the_count_of_changes_goes_up_by_one_at_each_change() {
    let day = cycle();
    let mut before = day.at(0);
    for tick in 1..5_000 {
        let now = day.at(tick);
        if before.to_change == 1 {
            assert_eq!(now.changes, before.changes + 1, "tick {tick}");
            assert_ne!(now.phase, before.phase);
        } else {
            assert_eq!(now.changes, before.changes, "tick {tick}");
            assert_eq!(now.to_change, before.to_change - 1);
        }
        before = now;
    }
}

#[test]
fn the_clock_stretches_each_phase_to_its_hours() {
    let day = cycle();
    assert_eq!(day.at(250).minute, 6 * 60);
    assert_eq!(day.at(400).minute, 9 * 60);
    assert_eq!(day.at(550).minute, 12 * 60);
    assert_eq!(day.at(1_150).minute, 22 * 60);
    assert_eq!(day.at(1_200).minute, 2 * 60, "past midnight");
    let time = day.clock_time(2_400);
    assert_eq!((time.day, time.to_string()), (2, "09:00".to_owned()));
}

#[test]
fn the_minute_and_the_tick_agree_on_the_phase() {
    let day = cycle();
    for tick in 0..day.ticks_per_day() {
        let now = day.at(tick);
        assert_eq!(day.phase_at_minute(now.minute), now.phase, "tick {tick}");
    }
    assert_eq!(day.phase_at_minute(MINUTES_PER_DAY + 6 * 60), "morning");
}

#[test]
fn a_phase_knows_its_hours() {
    let day = cycle();
    assert_eq!(day.minutes_of("morning"), Some((360, 720)));
    assert_eq!(day.minutes_of("night"), Some((1_320, 1_800)));
    assert_eq!(day.minutes_of("noon"), None);
}

#[test]
fn a_phase_that_starts_after_midnight_still_starts_inside_the_day() {
    let day = DayCycle::new(&PHASES, 0, 20 * 60).expect("the phases make a day");
    assert_eq!(day.minutes_of("evening"), Some((120, 720)));
}

#[test]
fn the_last_tick_has_a_phase_too() {
    let day = cycle();
    assert_eq!(day.at(u64::MAX).phase, day.phase_at(u64::MAX % 1_000));
}

#[test]
fn phases_that_do_not_make_a_day_are_rejected() {
    let with = |change: fn(&mut DayPhase<&str>)| {
        let mut phases = PHASES;
        change(&mut phases[1]);
        DayCycle::new(&phases, 250, 360).is_err()
    };
    assert!(!with(|_| {}));
    assert!(with(|phase| phase.ticks = 0));
    assert!(with(|phase| phase.ticks = u64::MAX));
    assert!(with(|phase| phase.minutes = 0));
    assert!(with(|phase| phase.minutes += 1));
    assert!(with(|phase| phase.minutes = u64::MAX));
    assert!(DayCycle::new(&PHASES, 1_000, 360).is_err());
    assert!(DayCycle::new(&PHASES, 0, MINUTES_PER_DAY).is_err());
    assert!(DayCycle::<&str>::new(&[], 0, 0).is_err());
}

#[test]
fn the_default_day_is_twenty_minutes_with_a_short_night() {
    let day = DayCycle::default();
    assert_eq!(day, DayCycle::DEFAULT);
    assert_eq!(day.ticks_per_day(), DEFAULT_TICKS_PER_DAY);
    assert_eq!(day.phase_at(6_000), DayNight::Day);
    assert_eq!(day.phase_at(5_999), DayNight::Night);
    assert_eq!(day.clock_time(6_000).to_string(), "06:00");
    assert_eq!(day.minutes_of(DayNight::Night), Some((1_260, 1_800)));
}
