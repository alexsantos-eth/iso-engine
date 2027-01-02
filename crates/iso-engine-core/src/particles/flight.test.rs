use super::*;

#[test]
fn a_waver_stays_within_its_strength_and_differs_by_phase() {
    let smoke = Flight {
        waver: (0.3, 0.2),
        ..Flight::DEFAULT
    };
    for age in (0..5_000).step_by(37) {
        let (x, y) = smoke.waver(f64::from(age), 0.4);
        assert!(x.abs() <= 0.3 && y.abs() <= 0.2);
    }
    assert_ne!(smoke.waver(700.0, 0.1), smoke.waver(700.0, 0.6));
}

#[test]
fn a_flight_is_straight_by_default() {
    assert_eq!(Flight::default().waver(321.0, 0.7), (0.0, 0.0));
}
