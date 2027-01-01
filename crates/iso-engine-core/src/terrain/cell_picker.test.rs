use super::*;

fn columns() -> impl Iterator<Item = (i32, i32)> {
    (-50..50).flat_map(|x| (-50..50).map(move |y| (x, y)))
}

#[test]
fn each_variant_covers_its_share() {
    let picker = CellPicker::new(7, &[0.1, 0.3]).expect("it covers something");
    let count = |wanted| {
        columns()
            .filter(|&(x, y)| picker.pick(x, y) == wanted)
            .count() as f64
            / 10_000.0
    };
    assert!((count(Some(0)) - 0.1).abs() < 0.02);
    assert!((count(Some(1)) - 0.3).abs() < 0.03);
    assert!((count(None) - 0.6).abs() < 0.03);
}

#[test]
fn without_chances_there_is_nothing_to_pick() {
    assert_eq!(CellPicker::new(7, &[]), None);
    assert_eq!(CellPicker::new(7, &[0.0, -1.0]), None);
}

#[test]
fn every_look_is_as_likely() {
    for look in 0..3 {
        let share = columns()
            .filter(|&(x, y)| look_of(3, x, y, 3) == look)
            .count();
        assert!((3000..3700).contains(&share), "{share}");
    }
    assert!(columns().all(|(x, y)| look_of(3, x, y, 1) == 0));
}
