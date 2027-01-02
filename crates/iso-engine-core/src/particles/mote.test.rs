use super::*;

fn mote() -> Mote<()> {
    Mote {
        speed: [1.0, -2.0, 3.0],
        life_ms: 1_000.0,
        ..Mote::default()
    }
}

#[test]
fn it_flies_straight_when_nothing_pulls_it() {
    let mut mote = mote();
    mote.fly(&Flight::DEFAULT, 0.5);
    let expected = AirPoint {
        x: 0.5,
        y: -1.0,
        height: 1.5,
    };
    assert_eq!(mote.at, expected);
    assert_eq!(mote.speed, [1.0, -2.0, 3.0]);
}

#[test]
fn gravity_brings_it_down_and_the_air_slows_it() {
    let heavy = Flight {
        gravity: 9.0,
        ..Flight::DEFAULT
    };
    let mut falling = mote();
    for _ in 0..60 {
        falling.fly(&heavy, 1.0 / 60.0);
    }
    assert!(falling.speed[2] < -5.9 && falling.speed[0] == 1.0);
    let thick = Flight {
        drag: 4.0,
        ..Flight::DEFAULT
    };
    let mut slowed = mote();
    slowed.fly(&thick, 0.1);
    assert!((slowed.speed[0] - 0.6).abs() < 1e-12);
    slowed.fly(&thick, 10.0);
    assert_eq!(slowed.speed, [0.0; 3]);
}

#[test]
fn it_shows_in_the_middle_of_its_life() {
    assert_eq!(fade(0.0, 1_000.0, 200.0), 0.0);
    assert_eq!(fade(500.0, 1_000.0, 200.0), 1.0);
    assert_eq!(fade(100.0, 1_000.0, 200.0), 0.5);
    assert_eq!(fade(1_000.0, 1_000.0, 200.0), 0.0);
    // A life shorter than its two edges still shows whole for an instant.
    assert_eq!(fade(50.0, 100.0, 200.0), 1.0);
    let mut mote = mote();
    mote.age_ms = 250.0;
    assert_eq!((mote.spent(), mote.fade(500.0)), (0.25, 0.5));
}
