use super::*;

const HEARING: HearingConfig = HearingConfig::DEFAULT;

#[test]
fn a_source_is_full_near_falls_off_and_goes_silent_far() {
    assert_eq!(HEARING.gain(0.0), 1.0);
    assert_eq!(HEARING.gain(HEARING.near), 1.0);
    assert_eq!(HEARING.gain(HEARING.far), 0.0);
    assert_eq!(HEARING.gain(f64::NAN), 0.0);
    let gains: Vec<f64> = (0..=40).map(|d| HEARING.gain(f64::from(d) / 3.0)).collect();
    assert!(
        gains.is_sorted_by(|a, b| a >= b),
        "it never rises with distance"
    );
    assert!(HEARING.gain(6.0) < 0.5, "halfway it is already well down");
}

#[test]
fn the_gain_between_two_points_is_that_of_their_distance() {
    let (here, there) = (GridPoint { x: 1.0, y: 1.0 }, GridPoint { x: 4.0, y: 5.0 });
    assert_eq!(columns_between(here, there), 5.0);
    assert_eq!(HEARING.gain_between(here, there), HEARING.gain(5.0));
}

#[test]
fn sources_add_up_without_passing_full() {
    assert_eq!(heard_together([]), 0.0);
    assert!((heard_together([0.5, 0.5]) - 0.75).abs() < 1e-12);
    assert!(heard_together([0.9; 10]) <= 1.0);
    assert_eq!(heard_together([-1.0, 2.0]), 1.0, "gains are clamped");
}

#[test]
fn a_level_eases_towards_its_target() {
    assert_eq!(ease_level(0.0, 1.0, 0.0, 180.0), 0.0);
    assert!((ease_level(0.0, 1.0, 180.0, 180.0) - 0.5).abs() < 1e-12);
    assert!(ease_level(1.0, 0.0, 3600.0, 180.0) < 1e-5);
    assert!(
        (ease_level(0.2, 0.8, -5.0, 180.0) - 0.2).abs() < 1e-12,
        "time never runs backwards"
    );
}
