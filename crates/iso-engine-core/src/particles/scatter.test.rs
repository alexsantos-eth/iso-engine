use super::*;

#[test]
fn a_seed_always_gives_the_same_numbers() {
    let (mut one, mut same, mut other) = (Scatter::new(7), Scatter::new(7), Scatter::new(99));
    assert_eq!([one.bits(), one.bits()], [same.bits(), same.bits()]);
    assert_ne!(one.unit(), other.unit());
}

#[test]
fn a_seed_of_zero_is_as_good_as_any() {
    let mut scatter = Scatter::new(0);
    assert_ne!(scatter.bits(), scatter.bits());
}

#[test]
fn the_numbers_spread_over_the_range() {
    let mut scatter = Scatter::new(3);
    let rolls: Vec<f64> = (0..4_000).map(|_| scatter.range(2.0, 6.0)).collect();
    assert!(rolls.iter().all(|roll| (2.0..6.0).contains(roll)));
    let mean = rolls.iter().sum::<f64>() / rolls.len() as f64;
    assert!((mean - 4.0).abs() < 0.1, "{mean}");
    assert!((0..100).all(|_| (0.0..TAU).contains(&scatter.angle())));
}

#[test]
fn every_item_gets_picked() {
    let mut scatter = Scatter::new(11);
    let picks: Vec<char> = (0..60)
        .filter_map(|_| scatter.pick(&['a', 'b', 'c']).copied())
        .collect();
    assert_eq!(picks.len(), 60);
    assert!(['a', 'b', 'c'].iter().all(|item| picks.contains(item)));
    assert_eq!(scatter.pick::<u8>(&[]), None);
}

#[test]
fn a_disc_is_filled_evenly() {
    let mut scatter = Scatter::new(5);
    let away: Vec<f64> = (0..4_000)
        .map(|_| scatter.in_disc((10.0, -4.0), 2.0))
        .map(|(x, y)| (x - 10.0).hypot(y + 4.0))
        .collect();
    assert!(away.iter().all(|away| *away <= 2.0));
    // Half of the area of a disc is within 0.707 of its radius.
    let inner = away
        .iter()
        .filter(|away| **away < 2.0 * 0.5_f64.sqrt())
        .count();
    assert!((1_800..2_200).contains(&inner), "{inner}");
}
