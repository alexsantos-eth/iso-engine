use super::super::body::Presser;
use super::super::step::tests::{Beast, ground_from};
use super::*;
use crate::creatures::step_creature;
use crate::grid::WorldCoord;

fn crab(x: i32, y: i32) -> Creature<Beast> {
    let mut crab = Creature::new(Beast::Crab, 1, WorldCoord { x, y }, 0);
    crab.rest_ticks = 10_000;
    crab
}

fn presser(x: f64, y: f64) -> Presser {
    Presser {
        at: GridPoint { x, y },
        feet: 0.0,
        radius: 0.2,
    }
}

#[test]
fn a_body_that_presses_throws_it_away_and_it_comes_back_to_its_cell() {
    let ground = ground_from(&["00000", "00000", "00000", "00000", "00000"]);
    let mut crab = crab(2, 2);
    crab.shove = Some(presser(1.9, 2.0));
    step_creature(&mut crab, &ground, |_| false);
    crab.shove = None;
    for _ in 0..6 {
        step_creature(&mut crab, &ground, |_| false);
    }
    assert!(
        crab.offset.x > 0.05,
        "thrown away from the body: {:?}",
        crab.offset
    );
    assert!(crab.offset.y.abs() < 1e-9);
    assert_eq!(
        crab.cell,
        WorldCoord { x: 2, y: 2 },
        "it is still on its cell"
    );
    for _ in 0..200 {
        step_creature(&mut crab, &ground, |_| false);
    }
    assert_eq!(
        crab.offset,
        GridPoint::default(),
        "and then it settles back"
    );
}

#[test]
fn a_wall_stops_the_throw() {
    let ground = ground_from(&["00000", "00000", "00~00", "00000", "00000"]);
    let mut crab = crab(1, 2);
    crab.shove = Some(presser(0.9, 2.0));
    for _ in 0..10 {
        step_creature(&mut crab, &ground, |_| false);
    }
    assert!(
        crab.position().x < 1.5,
        "it does not end up in the water: {:?}",
        crab.position()
    );
}

#[test]
fn the_config_sets_how_hard_it_is_thrown() {
    let ground = ground_from(&["00000", "00000", "00000", "00000", "00000"]);
    let far = |restitution_max: f64| {
        let mut wander = Beast::Crab.wander();
        wander.bump.max_push = restitution_max;
        let mut crab = crab(2, 2).with_wander(wander);
        crab.shove = Some(presser(1.85, 2.0));
        step_creature(&mut crab, &ground, |_| false);
        crab.shove = None;
        for _ in 0..3 {
            step_creature(&mut crab, &ground, |_| false);
        }
        crab.offset.x
    };
    assert!(far(0.3) > far(0.08));
}

#[test]
fn it_stays_put_while_the_body_is_beside_it_instead_of_shaking() {
    let ground = ground_from(&["00000", "00000", "00000", "00000", "00000"]);
    let mut crab = crab(2, 2);
    let beside = presser(1.85, 2.0);
    crab.presser = Some(beside);
    let mut throws = 0;
    let mut before = crab.offset;
    for _ in 0..120 {
        crab.shove = crab.body().pressed_by(&beside).then_some(beside);
        step_creature(&mut crab, &ground, |_| false);
        if crab.offset != before && crab.knock.x.hypot(crab.knock.y) == 0.0 {
            throws += 1;
        }
        before = crab.offset;
    }
    let rest = crab.offset;
    for _ in 0..30 {
        crab.shove = crab.body().pressed_by(&beside).then_some(beside);
        step_creature(&mut crab, &ground, |_| false);
    }
    assert_eq!(
        crab.offset, rest,
        "it does not creep back into the body ({throws})"
    );
}

#[test]
fn it_is_never_thrown_farther_than_the_drift() {
    let ground = ground_from(&["000000", "000000", "000000", "000000", "000000"]);
    let mut wander = Beast::Crab.wander();
    wander.drift = 0.2;
    let mut crab = crab(2, 2).with_wander(wander);
    for _ in 0..40 {
        crab.shove = Some(presser(crab.position().x - 0.1, 2.0));
        step_creature(&mut crab, &ground, |_| false);
    }
    assert!(
        crab.offset.x.hypot(crab.offset.y) <= 0.2 + 1e-9,
        "{:?}",
        crab.offset
    );
}
