use super::*;
use crate::actors::ground::tests::*;
use crate::grid::WorldCoord;

fn ground_with_rock(rows: &[&str], at: WorldCoord) -> CellGround {
    let mut ground = ground_from(rows);
    ground.obstacles.insert(
        at,
        vec![Obstacle {
            walkable: false,
            height: None,
            elevation: None,
            side: Some(0.5),
            centre: None,
        }],
    );
    ground
}

#[test]
fn walking_into_an_entity_throws_the_walker_back() {
    let mut ground = ground_with_rock(
        &["........", "........", "........"],
        WorldCoord { x: 5, y: 1 },
    );
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.0 });
    walker.walk = GridPoint { x: 1.0, y: 0.0 };
    let mut ticks = 0;
    while walker.feedback.bumps == 0 {
        step(&mut walker, &mut ground, 1);
        ticks += 1;
        assert!(ticks < 100, "the walker never reached the rock");
    }
    let hit = walker.x;
    assert!(walker.feedback.bump_impact >= C.bump.min_impact);
    assert!(walker.is_knocked_back());
    assert!(
        walker.x < walker.previous.x,
        "the bump pushes back on the tick it lands"
    );
    let feedback = &walker.feedback;
    assert!(feedback.bump_away.x < -0.99, "thrown back along -x");
    assert!(
        (feedback.bump_at.x - (walker.previous.x + C.body.radius)).abs() < 1e-9,
        "the bump strikes at the front edge of the body, at {}",
        feedback.bump_at.x
    );
    assert!(feedback.bump_at.x < 4.75, "and not inside the rock");
    let mut recoil = 0;
    while walker.is_knocked_back() {
        step(&mut walker, &mut ground, 1);
        recoil += 1;
        assert!(recoil <= 5, "the push back dies within a few ticks");
    }
    assert!(
        recoil >= 2,
        "a push back, not a single snap: {recoil} ticks"
    );
    assert!(walker.x < hit, "it was thrown back off the rock");
    assert!(
        hit - walker.x < 0.6,
        "a light hit, not a launch: {}",
        hit - walker.x
    );
}

#[test]
fn leaning_on_an_entity_after_a_bump_does_not_bounce_again() {
    let mut ground = ground_with_rock(
        &["........", "........", "........"],
        WorldCoord { x: 5, y: 1 },
    );
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.0 });
    walker.walk = GridPoint { x: 1.0, y: 0.0 };
    step(&mut walker, &mut ground, 200);
    assert_eq!(walker.feedback.bumps, 1, "one bounce, then a lean");
    assert!(
        walker.x > 4.5 - C.body.radius - 1e-3 - 0.1,
        "it ends against the rock"
    );
    assert!(!walker.is_knocked_back());
}

#[test]
fn a_terrain_wall_stops_without_a_bump() {
    let mut ground = ground_from(&["....33..", "....33..", "....33.."]);
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.0 });
    walker.walk = GridPoint { x: 1.0, y: 0.0 };
    walker.running = true;
    step(&mut walker, &mut ground, 60);
    assert_eq!(walker.feedback.bumps, 0);
    assert!(walker.x < 3.5);
}

fn ground_with_body(rows: &[&str], at: WorldCoord, centre: GridPoint) -> CellGround {
    let mut ground = ground_from(rows);
    ground.obstacles.insert(
        at,
        vec![Obstacle {
            walkable: false,
            height: Some(C.body.height),
            elevation: Some(0.0),
            side: Some(C.body.radius * 2.0),
            centre: Some(centre),
        }],
    );
    ground
}

fn clear_of(walker: &Walker, centre: GridPoint) -> bool {
    let reach = C.body.radius * 2.0 - 1e-6;
    (walker.x - centre.x).abs() >= reach || (walker.y - centre.y).abs() >= reach
}

#[test]
fn falling_onto_a_body_throws_the_walker_off_it_instead_of_back_to_safety() {
    let centre = GridPoint { x: 3.0, y: 1.0 };
    let mut ground = ground_with_body(
        &["......", "......", "......"],
        WorldCoord { x: 3, y: 1 },
        centre,
    );
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.0 });
    walker.x = 3.1;
    walker.height = 1.0;
    walker.vertical_speed = Some(0.0);
    step(&mut walker, &mut ground, 40);
    assert!(
        walker.x > 3.1,
        "thrown off the far side, not rescued: at {}",
        walker.x
    );
    assert!(
        clear_of(&walker, centre),
        "it ends clear of the body, at {}",
        walker.x
    );
    assert_eq!(walker.vertical_speed, None);
    assert_eq!(walker.height, 0.0);
    assert!(walker.feedback.bumps >= 1);
}

#[test]
fn a_body_stepping_into_the_walker_pushes_it_out() {
    let centre = GridPoint { x: 3.15, y: 1.0 };
    let mut ground = ground_with_body(
        &["......", "......", "......"],
        WorldCoord { x: 3, y: 1 },
        centre,
    );
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.0 });
    walker.x = 3.0;
    walker.last_safe.x = 1.0;
    step(&mut walker, &mut ground, 40);
    assert!(
        walker.x < 3.0 && walker.x > 2.0,
        "pushed out the near side, not rescued: at {}",
        walker.x
    );
    assert!(
        clear_of(&walker, centre),
        "it ends clear of the body, at {}",
        walker.x
    );
    assert_eq!(walker.vertical_speed, None);
    assert_eq!(C.pace(&walker), crate::actors::Pace::Still);
}

#[test]
fn a_bump_without_restitution_only_stops() {
    let mut config = C;
    config.bump.restitution = 0.0;
    let ground = ground_with_rock(&["......", "......"], WorldCoord { x: 3, y: 0 });
    let mut walker = config.spawn(&ground, GridPoint { x: 1.0, y: 0.0 });
    walker.walk = GridPoint { x: 1.0, y: 0.0 };
    config.step(&mut walker, &ground, &mut crate::actors::NoMoves, 60);
    assert_eq!(walker.feedback.bumps, 0);
    assert!(walker.x < 2.56 && walker.velocity == STILL);
}

#[test]
fn a_body_right_inside_another_still_finds_a_way_out() {
    let centre = GridPoint { x: 3.0, y: 1.0 };
    let mut ground = ground_with_body(
        &["......", "......", "......"],
        WorldCoord { x: 3, y: 1 },
        centre,
    );
    let mut walker = C.spawn(&ground, centre);
    step(&mut walker, &mut ground, 40);
    assert!(clear_of(&walker, centre) && walker.x > centre.x);
}

#[test]
fn a_push_dies_against_a_wall() {
    let mut ground = ground_from(&["033"]);
    let mut walker = C.spawn(&ground, GridPoint { x: 0.28, y: 0.0 });
    walker.knockback = GridPoint { x: 0.2, y: 0.0 };
    step(&mut walker, &mut ground, 1);
    assert_eq!((walker.x, walker.knockback), (0.28, STILL));
}
