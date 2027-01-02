use super::*;

const OPTIONS: [(usize, f64); 4] = [(0, 1.0), (4, 6.0), (7, 0.0), (9, 1.0)];

fn picks(x: i32) -> Picks {
    Picks::new(3, WorldCoord { x, y: 5 }, OPTIONS)
}

#[test]
fn everything_that_weighs_comes_once() {
    for x in 0..50 {
        let mut all: Vec<_> = picks(x).collect();
        assert_eq!(
            all,
            picks(x).collect::<Vec<_>>(),
            "always in the same order"
        );
        all.sort_unstable();
        assert_eq!(all, [0, 4, 9]);
    }
    assert_eq!(Picks::new(3, WorldCoord { x: 0, y: 0 }, []).next(), None);
}

#[test]
fn what_weighs_more_tends_to_come_first() {
    let first = |wanted| {
        (0..800)
            .filter(|&x| picks(x).next() == Some(wanted))
            .count()
    };
    assert!((540..660).contains(&first(4)), "{}", first(4));
    assert!(first(0) > 50 && first(9) > 50);
}

#[test]
fn a_must_comes_before_everything_and_only_once() {
    for must in [9, 30] {
        let all: Vec<_> = picks(1).after(Some(must)).collect();
        assert_eq!(all[0], must);
        assert_eq!(all.iter().filter(|one| **one == must).count(), 1);
    }
    assert!(picks(1).after(None).eq(picks(1)));
}
