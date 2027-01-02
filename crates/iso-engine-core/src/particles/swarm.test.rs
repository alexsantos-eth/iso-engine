use super::*;

fn mote(kind: u8, life_ms: f64) -> Mote<u8> {
    Mote {
        kind,
        life_ms,
        speed: [1.0, 0.0, 0.0],
        ..Mote::default()
    }
}

#[test]
fn a_full_swarm_takes_no_more() {
    let mut swarm = Swarm::new(2);
    assert!(swarm.is_empty());
    assert!(swarm.throw(mote(0, 10.0)) && swarm.throw(mote(1, 10.0)));
    assert!(swarm.is_full() && !swarm.throw(mote(2, 10.0)));
    assert_eq!(swarm.len(), 2);
    swarm.clear();
    assert!(swarm.is_empty() && swarm.throw(mote(3, 10.0)));
}

#[test]
fn they_age_fly_and_go() {
    let mut swarm = Swarm::new(8);
    swarm.throw(mote(0, 100.0));
    swarm.throw(mote(1, 1_000.0));
    swarm.fly(500.0, &Flight::DEFAULT);
    let left: Vec<_> = swarm.iter().map(|mote| (mote.kind, mote.at.x)).collect();
    assert_eq!(left, [(1, 0.5)]);
    swarm.fly(-50.0, &Flight::DEFAULT);
    assert_eq!(swarm.iter().next().map(|mote| mote.age_ms), Some(500.0));
}

#[test]
fn each_kind_can_move_its_own_way() {
    let mut swarm = Swarm::new(8);
    swarm.throw(mote(0, 1_000.0));
    swarm.throw(mote(1, 1_000.0));
    swarm.advance(100.0, |mote, seconds| {
        if mote.kind == 1 {
            mote.fly(&Flight::DEFAULT, seconds);
        }
    });
    let places: Vec<f64> = (&swarm).into_iter().map(|mote| mote.at.x).collect();
    assert_eq!(places, [0.0, 0.1]);
    swarm.retain(|mote| mote.at.x > 0.0);
    assert_eq!(swarm.len(), 1);
}

#[test]
fn births_add_up_between_frames() {
    let mut births = Births::default();
    let mut born = 0;
    for _ in 0..10 {
        births.owe(0.25);
        while births.take() {
            born += 1;
        }
    }
    assert_eq!(born, 2);
    births.owe(3.0);
    births.forget();
    assert!(!births.take());
}
