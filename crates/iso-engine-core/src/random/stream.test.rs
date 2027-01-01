use super::*;

#[test]
fn a_seed_always_gives_the_same_numbers() {
    let take = |seed| {
        let mut stream = RandomStream::new(seed);
        [stream.roll(), stream.roll(), stream.roll()]
    };
    assert_eq!(take(7), take(7));
    assert_ne!(take(7), take(8));
}

#[test]
fn the_numbers_spread_over_the_whole_unit() {
    let mut stream = RandomStream::new(1);
    let rolls: Vec<f64> = (0..4_000).map(|_| stream.roll()).collect();
    assert!(rolls.iter().all(|roll| (0.0..1.0).contains(roll)));
    let mean = rolls.iter().sum::<f64>() / rolls.len() as f64;
    assert!((mean - 0.5).abs() < 0.03, "{mean}");
}

#[test]
fn a_range_keeps_the_numbers_inside() {
    let mut stream = RandomStream::new(3);
    for _ in 0..200 {
        assert!((2.0..5.0).contains(&stream.between((2.0, 5.0))));
    }
    assert_eq!(stream.between((4.0, 4.0)), 4.0);
}
