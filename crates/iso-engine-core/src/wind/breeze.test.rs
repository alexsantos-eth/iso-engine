use super::*;

#[test]
fn gusts_come_and_go_within_their_range() {
    let wind = WindConfig::default();
    let gusts: Vec<f64> = (0..4000)
        .map(|step| wind.gust_at(f64::from(step) * 50.0))
        .collect();
    let (low, high) = (wind.gust.0 - wind.gust.1, wind.gust.0 + wind.gust.1);
    assert!(
        gusts
            .iter()
            .all(|gust| (low - 1e-9..=high + 1e-9).contains(gust))
    );
    let most = gusts.iter().copied().fold(f64::MIN, f64::max);
    let least = gusts.iter().copied().fold(f64::MAX, f64::min);
    assert!(
        most - least > wind.gust.1,
        "they are felt: {least} to {most}"
    );
}

#[test]
fn it_pushes_its_own_way_and_harder_with_its_strength() {
    let wind = WindConfig {
        direction: (-1.0, 0.0),
        ..WindConfig::DEFAULT
    };
    let (x, y) = wind.push_at(700.0, 1.0);
    assert!(x < 0.0 && y == 0.0);
    assert!((wind.push_at(700.0, 2.0).0 - 2.0 * x).abs() < 1e-12);
    assert_eq!(wind.push_at(700.0, 0.0).0, 0.0);
}

#[test]
fn a_wind_without_gusts_is_steady() {
    let wind = WindConfig {
        gust: (1.0, 0.0),
        ..WindConfig::DEFAULT
    };
    assert_eq!(wind.push_at(0.0, 1.5), wind.push_at(12_345.0, 1.5));
}
