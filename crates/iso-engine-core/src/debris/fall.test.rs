use super::*;

fn fragment(velocity: [f64; 3]) -> Fragment {
    Fragment {
        part: 0,
        start: [0.0, 0.0, 1.0],
        velocity,
    }
}

fn flat(top: f64) -> impl Fn(i32, i32) -> Option<Floor> {
    move |_, _| Some(Floor { top, water: false })
}

#[test]
fn a_piece_comes_to_rest_on_flat_ground() {
    let body =
        DebrisConfig::DEFAULT.settle(&fragment([1.0, 0.0, 3.0]), [0.5, 0.5], 4.0, &flat(4.0));
    assert!(body.resting && !body.afloat);
    assert!((body.at[2] - 4.0).abs() < 1e-9);
    assert!(body.at[0] > 0.5);
}

#[test]
fn a_piece_thrown_off_a_ledge_falls_to_the_level_below() {
    // Columns with x < 1 are at level 3, the rest at level 1.
    let ground = |x: i32, _| {
        Some(Floor {
            top: if x < 1 { 3.0 } else { 1.0 },
            water: false,
        })
    };
    let body = DebrisConfig::DEFAULT.settle(&fragment([2.0, 0.0, 2.5]), [0.5, 0.5], 3.0, &ground);
    assert!(body.at[0] >= 1.0, "it left the ledge: {:?}", body.at);
    assert!((body.at[2] - 1.0).abs() < 1e-9, "{:?}", body.at);
}

#[test]
fn a_piece_that_lands_in_water_floats_there() {
    let ground = |x: i32, _| {
        Some(if x < 1 {
            Floor {
                top: 2.0,
                water: false,
            }
        } else {
            Floor {
                top: 0.0,
                water: true,
            }
        })
    };
    let body = DebrisConfig::DEFAULT.settle(&fragment([2.0, 0.0, 2.5]), [0.5, 0.5], 2.0, &ground);
    assert!(body.afloat);
    assert!((body.at[2]).abs() < 1e-9);
}

#[test]
fn a_taller_column_turns_the_piece_back() {
    // A wall of columns from x = 1 on, two blocks above the floor.
    let ground = |x: i32, _| {
        Some(Floor {
            top: if x >= 1 { 3.0 } else { 1.0 },
            water: false,
        })
    };
    let body = DebrisConfig::DEFAULT.settle(&fragment([3.0, 0.0, 1.0]), [0.5, 0.5], 1.0, &ground);
    assert!(body.at[0] < 1.0, "{:?}", body.at);
    assert!((body.at[2] - 1.0).abs() < 1e-9);
}

#[test]
fn the_same_throw_ends_the_same_way() {
    let first =
        DebrisConfig::DEFAULT.settle(&fragment([1.3, -0.7, 3.1]), [0.5, 0.5], 2.0, &flat(2.0));
    let again =
        DebrisConfig::DEFAULT.settle(&fragment([1.3, -0.7, 3.1]), [0.5, 0.5], 2.0, &flat(2.0));
    assert_eq!(first, again);
}

#[test]
fn a_piece_over_nothing_stays_where_it_is() {
    let body =
        DebrisConfig::DEFAULT.settle(&fragment([1.0, 0.0, 1.0]), [0.5, 0.5], 2.0, &|_, _| None);
    assert_eq!(body.at, [0.5, 0.5, 3.0]);
    assert!(body.resting && !body.afloat);
}

#[test]
fn a_piece_that_never_settles_is_put_to_rest_in_time() {
    let rubber = DebrisConfig {
        bounce: 1.0,
        fall_limit: 0.5,
        ..DebrisConfig::DEFAULT
    };
    let body = rubber.settle(&fragment([0.0, 0.0, 1.0]), [0.5, 0.5], 0.0, &flat(0.0));
    assert!(body.resting);
    assert!((body.age - 0.5).abs() < 0.02, "{}", body.age);
}

#[test]
fn a_heavier_world_brings_pieces_down_sooner() {
    let heavy = DebrisConfig {
        gravity: 60.0,
        ..DebrisConfig::DEFAULT
    };
    let throw = fragment([1.0, 0.0, 3.0]);
    let age = |config: DebrisConfig| config.settle(&throw, [0.5, 0.5], 0.0, &flat(0.0)).age;
    assert!(age(heavy) < age(DebrisConfig::DEFAULT));
}
