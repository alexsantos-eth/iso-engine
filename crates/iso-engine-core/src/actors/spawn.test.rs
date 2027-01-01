use super::*;
use crate::actors::ground::tests::*;

#[test]
fn find_spawn_on_walkable() {
    let ground = ground_from(&["0"]);
    let spawn = C.body.find_spawn(&ground, GridPoint { x: 0.5, y: 0.5 }, 32);
    assert_eq!(spawn.x, 0.0);
    assert_eq!(spawn.y, 0.0);
}

#[test]
fn find_spawn_empty_ground() {
    let ground = ground_from(&[]);
    let spawn = C.body.find_spawn(&ground, GridPoint { x: 2.0, y: 3.0 }, 32);
    assert_eq!(spawn.x, 2.0);
    assert_eq!(spawn.y, 3.0);
    assert_eq!(spawn.elevation, 0.0);
}

#[test]
fn a_spawn_keeps_off_the_water_and_falls_back_to_it() {
    let at = GridPoint { x: 0.0, y: 0.0 };
    let shore = C.body.find_spawn(&ground_from(&["~~0"]), at, 32);
    assert_eq!(shore.x, 2.0);
    let sea = C.body.find_spawn(&ground_from(&["~~~"]), at, 32);
    assert_eq!(sea.x, 0.0);
    let short = C.body.find_spawn(&ground_from(&["~~0"]), at, 1);
    assert_eq!(short.x, 0.0);
}
