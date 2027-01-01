use crate::actors::climb_shares;
use crate::actors::ground::tests::*;

/// A flight is taken one tread at a time: the feet lift onto a step and rest on it, instead of
/// gliding up a ramp.
#[test]
fn a_flight_rises_one_tread_at_a_time() {
    let steps = f64::from(C.stairs.steps);
    assert_eq!(C.stairs.rise(0.0), 0.0);
    assert!((C.stairs.rise(1.0) - 1.0).abs() < 1e-9);
    for tread in 0..=C.stairs.steps {
        let at = f64::from(tread) / steps;
        assert!(
            (C.stairs.rise(at) - at).abs() < 1e-9,
            "it stands on tread {tread} when it has walked {at} of the flight"
        );
    }
    let mut last = 0.0;
    for tick in 0..=200 {
        let share = C.stairs.rise(f64::from(tick) / 200.0);
        assert!(
            share >= last - 1e-9,
            "its feet never sink: {share} after {last}"
        );
        last = share;
    }
    let middle = 0.5 / steps;
    assert!(
        C.stairs.rise(middle) > middle + 0.05,
        "halfway through a tread the foot is already most of the way onto it"
    );
}

/// Each tread is hopped onto: the body pops a little and lands back on the step.
#[test]
fn each_tread_is_hopped_onto_and_landed_on() {
    let steps = f64::from(C.stairs.steps);
    for tread in 0..=C.stairs.steps {
        let at = f64::from(tread) / steps;
        assert!(
            C.stairs.hop_at(at) < 1e-9,
            "it lands on tread {tread}: {}",
            C.stairs.hop_at(at)
        );
    }
    for tread in 0..C.stairs.steps {
        let middle = (f64::from(tread) + 0.3) / steps;
        let hop = C.stairs.hop_at(middle);
        assert!(
            hop > 0.0 && hop <= C.stairs.hop + 1e-9,
            "it is in the air between treads, barely: {hop}"
        );
    }
}

/// A ledge is pulled up and stepped over; a flight of stairs is walked, so its rise and its advance
/// happen together.
#[test]
fn a_climb_rises_before_it_advances_and_a_flight_does_both_at_once() {
    for progress in [0.25, 0.5, 0.75] {
        let (rise, advance) = climb_shares(&C.stairs, &C.ledge, true, progress);
        assert!((rise - progress).abs() < 1e-9, "a flight rises evenly");
        assert!((advance - progress).abs() < 1e-9, "and advances with it");
        let (rise, advance) = climb_shares(&C.stairs, &C.ledge, false, progress);
        assert!(rise > advance, "a ledge is pulled up before it is crossed");
    }
    assert_eq!(climb_shares(&C.stairs, &C.ledge, true, 1.0), (1.0, 1.0));
    assert_eq!(climb_shares(&C.stairs, &C.ledge, false, 1.0), (1.0, 1.0));
}
