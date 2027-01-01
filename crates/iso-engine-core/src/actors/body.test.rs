use super::*;
use crate::actors::ground::tests::*;

#[test]
fn the_walker_cannot_stand_off_the_map_in_water_or_above_the_climb() {
    let ground = ground_from(&["0~9"]);
    assert!(C.body.can_stand_on(&ground, 0, 0, 0.0));
    assert!(!C.body.can_stand_on(&ground, 5, 0, 0.0), "off the map");
    assert!(!C.body.can_stand_on(&ground, 1, 0, 0.0), "water");
    assert!(
        !C.body.can_stand_on(&ground, 2, 0, 0.0),
        "too high to climb"
    );
}

#[test]
fn a_walkable_or_a_far_off_obstacle_does_not_stop_the_walker_standing() {
    let mut ground = ground_from(&["000"]);
    let mut walkable = obstacle(1.0);
    walkable.walkable = true;
    ground
        .obstacles
        .insert(WorldCoord { x: 0, y: 0 }, vec![walkable]);
    // A square pushed a whole block away from the column it is listed on.
    let mut away = obstacle(0.2);
    away.centre = Some(GridPoint { x: 5.0, y: 5.0 });
    ground
        .obstacles
        .insert(WorldCoord { x: 1, y: 0 }, vec![away]);
    assert!(C.body.can_stand_on(&ground, 0, 0, 0.0));
    assert!(C.body.can_stand_on(&ground, 1, 0, 0.0));
}

#[test]
fn an_obstacle_blocks_standing_unless_it_is_low_enough_to_stand_on() {
    let mut ground = ground_from(&["000"]);
    ground
        .obstacles
        .insert(WorldCoord { x: 0, y: 0 }, vec![obstacle(1.0)]);
    let mut high = obstacle(1.0);
    high.elevation = Some(5.0);
    ground
        .obstacles
        .insert(WorldCoord { x: 1, y: 0 }, vec![high]);
    let mut loose = obstacle(1.0);
    loose.elevation = None;
    ground
        .obstacles
        .insert(WorldCoord { x: 2, y: 0 }, vec![loose]);
    assert!(!C.body.can_stand_on(&ground, 0, 0, 0.0), "a solid block");
    assert!(
        C.body.can_stand_on(&ground, 1, 0, 0.0),
        "a platform to stand on"
    );
    assert!(
        !C.body.can_stand_on(&ground, 2, 0, 0.0),
        "no height to stand on"
    );
}

#[test]
fn a_body_that_does_not_climb_takes_steps_but_not_ledges() {
    let ground = ground_from(&["012"]);
    let body = BodyConfig::DEFAULT;
    assert!(!body.can_stand_on(&ground, 1, 0, 0.0) && C.body.can_stand_on(&ground, 1, 0, 0.0));
    assert!(body.can_stand_on(&ground, 1, 0, 2.0), "it goes down");
    assert!(body.can_stand_on(&ground, 1, 0, 0.8), "that is only a step");
}

#[test]
fn what_is_not_made_yet_is_a_wall() {
    struct Unmade;
    impl Ground for Unmade {
        fn column_at(&self, _: i32, _: i32) -> Option<TerrainColumn> {
            None
        }
        fn obstacles_at(&self, _: i32, _: i32) -> Vec<Obstacle> {
            Vec::new()
        }
        fn is_made(&self, _: WorldCoord) -> bool {
            false
        }
    }
    let stride = Stride {
        to: GridPoint { x: 0.0, y: 0.0 },
        from: None,
        elevation: 0.0,
        feet: 5.0,
        airborne: true,
        reach: 1.0,
    };
    let reason = C.body.block_reason(&Unmade, &stride);
    assert_eq!(reason, Some(BlockReason::Terrain));
    assert!(
        C.body.fits(&CellGround::new(), &stride),
        "but a hole is not"
    );
}

#[test]
fn a_body_says_what_stops_it() {
    let mut ground = ground_from(&["00"]);
    ground
        .obstacles
        .insert(WorldCoord { x: 1, y: 0 }, vec![Obstacle::WALL]);
    let to = |x: f64| Stride {
        to: GridPoint { x, y: 0.0 },
        from: Some(GridPoint { x: 0.0, y: 0.0 }),
        elevation: 0.0,
        feet: 0.0,
        airborne: false,
        reach: 1.0,
    };
    assert_eq!(C.body.block_reason(&ground, &to(0.2)), None);
    assert_eq!(
        C.body.block_reason(&ground, &to(0.5)),
        Some(BlockReason::Obstacle)
    );
}
