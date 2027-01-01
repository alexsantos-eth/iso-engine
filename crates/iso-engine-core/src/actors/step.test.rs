use super::*;
use crate::actors::ground::tests::*;
use crate::actors::{Obstacle, ScreenDirections};
use crate::terrain::TerrainMaterial;

/// Walks the walker straight along `+y` into the middle of `(1, 1)` and reports where it came to
/// rest.
fn walk_into_centre(side: f64) -> GridPoint {
    let mut ground = ground_from(&["000", "000", "000"]);
    ground
        .obstacles
        .insert(WorldCoord { x: 1, y: 1 }, vec![obstacle(side)]);
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 0.0 });
    walker.walk = ScreenDirections {
        up: true,
        left: true,
        ..Default::default()
    }
    .on_ground();
    step(&mut walker, &mut ground, 20);
    GridPoint {
        x: walker.x,
        y: walker.y,
    }
}

#[test]
fn a_trunk_sized_collision_lets_the_walker_onto_the_cell_it_stands_on() {
    const TRUNK: f64 = 0.15;
    let at = walk_into_centre(TRUNK);

    let stop = C.body.radius + TRUNK / 2.0;
    assert!(
        (at.x - 1.0).abs() < 1e-9 && (at.y - (1.0 - stop)).abs() < 0.05,
        "stopped at the trunk, at {at:?}"
    );
    assert_eq!(
        column_of(at),
        WorldCoord { x: 1, y: 1 },
        "it walks onto the cell the tree grows on"
    );
}

#[test]
fn a_whole_block_collision_keeps_the_walker_off_the_cell() {
    let at = walk_into_centre(1.0);

    assert_eq!(
        column_of(at),
        WorldCoord { x: 1, y: 0 },
        "a house fills its cell, so the walker never steps onto it"
    );
}

fn stairs_ground() -> CellGround {
    let mut ground = ground_from(&["00111", "00111", "00111"]);
    if let Some(column) = ground.columns.get_mut(&WorldCoord { x: 2, y: 1 }) {
        column.surface = TerrainMaterial::Stairs;
    }
    if let Some(column) = ground.columns.get_mut(&WorldCoord { x: 1, y: 1 }) {
        column.surface = TerrainMaterial::Path;
    }
    ground
}

fn walk_onto_stairs(ground: &mut CellGround) -> Walker {
    let mut walker = C.spawn(&*ground, GridPoint { x: 1.0, y: 1.0 });
    walker.walk = ScreenDirections {
        right: true,
        up: true,
        ..Default::default()
    }
    .on_ground();
    for _ in 0..40 {
        step(&mut walker, ground, 1);
        if walker.climb.is_some() {
            break;
        }
    }
    walker
}

/// Stepping onto a stairs block starts a flight: it crosses the whole block instead of just
/// stepping over its edge.
#[test]
fn stepping_onto_a_stairs_block_starts_a_flight_across_it() {
    let mut ground = stairs_ground();
    let walker = walk_onto_stairs(&mut ground);
    let climb = walker.climb.expect("the walker starts a climb");
    assert!(climb.stairs, "the block it steps onto is a flight");
    assert_eq!(climb.ticks, C.stairs.ticks);
    let crossed = (climb.to.x - climb.from.x).hypot(climb.to.y - climb.from.y);
    assert!(
        crossed > C.stairs.reach * 0.9,
        "a flight crosses its block, not just its edge: {crossed}"
    );
    assert_eq!(
        column_of(climb.to),
        WorldCoord { x: 2, y: 1 },
        "and it ends on the flight itself, not past it"
    );
}

/// The same step onto a plain block one higher is still the old ledge climb.
#[test]
fn stepping_onto_a_plain_block_keeps_the_ledge_climb() {
    let mut ground = ground_from(&["00111", "00111", "00111"]);
    let walker = walk_onto_stairs(&mut ground);
    let climb = walker.climb.expect("the walker starts a climb");
    assert!(!climb.stairs);
    assert_eq!(climb.ticks, C.ledge.ticks);
}

/// A flight whose far end is closed by an entity in the next block ends as far along the flight as
/// the body fits, not back at its foot.
#[test]
fn a_flight_ends_next_to_the_entity_at_its_far_end() {
    let mut ground = stairs_ground();
    ground.obstacles.insert(
        WorldCoord { x: 3, y: 1 },
        vec![Obstacle {
            walkable: false,
            height: Some(1.0),
            elevation: Some(1.0),
            side: Some(1.0),
            centre: None,
        }],
    );
    let mut walker = walk_onto_stairs(&mut ground);
    assert!(walker.climb.is_some(), "the walker starts the flight");
    for _ in 0..C.stairs.ticks {
        step(&mut walker, &mut ground, 1);
    }
    let end = walker.x;
    step(&mut walker, &mut ground, 1);
    assert!(walker.climb.is_none(), "and the flight is over");
    assert!(
        end > 2.25,
        "the flight ends at the far edge of its top face, not at its start: {end}"
    );
    assert!(
        end <= 2.3 + 1e-6,
        "and the body stops clear of the entity, not inside it: {end}"
    );
}

/// Up a flight the walker takes the treads one at a time, hopping onto each one.
#[test]
fn a_flight_hops_its_walker_up_its_treads_one_at_a_time() {
    let mut ground = stairs_ground();
    let mut walker = walk_onto_stairs(&mut ground);
    let start = walker.elevation + walker.height;
    let mut feet = Vec::new();
    for _ in 0..C.stairs.ticks {
        step(&mut walker, &mut ground, 1);
        assert!(
            walker.height >= 0.0 && walker.height <= C.stairs.hop + 1e-9,
            "it hops onto each tread, it does not leap: {}",
            walker.height
        );
        feet.push(walker.elevation);
    }
    assert!(
        feet.windows(2).all(|pair| pair[1] >= pair[0]),
        "the tread under its feet only ever rises: {feet:?}"
    );
    assert!(
        feet.windows(2)
            .filter(|pair| pair[1] > pair[0] + 1e-9)
            .count()
            >= 2,
        "and it rises in steps, not in one glide: {feet:?}"
    );
    let top = feet.last().copied().expect("the flight takes ticks");
    assert!((top - (start + 1.0)).abs() < 1e-9, "it ends a block higher");
    step(&mut walker, &mut ground, 1);
    assert!(walker.climb.is_none(), "and the flight is over");
    assert!(
        (walker.elevation - (start + 1.0)).abs() < 1e-9,
        "standing on the top of the flight"
    );
    assert_eq!(walker.height, 0.0);
}

fn walk_down_stairs(ground: &mut CellGround) -> Walker {
    let mut walker = C.spawn(&*ground, GridPoint { x: 4.0, y: 1.0 });
    walker.walk = ScreenDirections {
        left: true,
        down: true,
        ..Default::default()
    }
    .on_ground();
    for _ in 0..80 {
        step(&mut walker, ground, 1);
        if walker.climb.is_some() {
            break;
        }
    }
    walker
}

/// Coming from the top, the walker walks a little way onto the flight before it starts down it.
#[test]
fn a_flight_is_walked_down_once_its_top_face_is_crossed() {
    let mut ground = stairs_ground();
    let mut walker = C.spawn(&ground, GridPoint { x: 4.0, y: 1.0 });
    walker.walk = ScreenDirections {
        left: true,
        down: true,
        ..Default::default()
    }
    .on_ground();
    let mut entered = None;
    for _ in 0..80 {
        step(&mut walker, &mut ground, 1);
        if column_of(GridPoint {
            x: walker.x,
            y: walker.y,
        }) == (WorldCoord { x: 2, y: 1 })
            && entered.is_none()
        {
            entered = Some(walker.x);
            assert!(
                walker.climb.is_none(),
                "the edge of the top face is still walked, not stepped down"
            );
        }
        if walker.climb.is_some() {
            break;
        }
    }
    let climb = walker.climb.expect("the walker starts down");
    assert!(climb.stairs, "it walks the steps down, it does not drop");
    let crossed = 2.5 - climb.from.x;
    assert!(
        crossed >= C.stairs.descent_share,
        "it crosses the top face before it starts down: {crossed}"
    );
    assert!(
        crossed < C.stairs.descent_share + 2.0 * C.walk_step(),
        "and it starts down as soon as it has: {crossed}"
    );
    assert!(climb.rise < 0.0, "a descent falls a block: {}", climb.rise);
    assert_eq!(
        column_of(climb.to),
        WorldCoord { x: 1, y: 1 },
        "and it ends on the road below"
    );
}

/// Down a flight it takes the same treads the other way, hopping down each one.
#[test]
fn a_flight_hops_its_walker_down_its_treads_one_at_a_time() {
    let mut ground = stairs_ground();
    let mut walker = walk_down_stairs(&mut ground);
    let start = walker.elevation + walker.height;
    let ticks = walker.climb.expect("a descent").ticks;
    assert_eq!(ticks, C.stairs.ticks, "it takes as long as the climb");
    let mut feet = Vec::new();
    for _ in 0..ticks {
        step(&mut walker, &mut ground, 1);
        assert!(
            walker.height >= 0.0 && walker.height <= C.stairs.hop + 1e-9,
            "it hops down each tread, it does not drop: {}",
            walker.height
        );
        feet.push(walker.elevation);
    }
    assert!(
        feet.windows(2).all(|pair| pair[1] <= pair[0]),
        "the tread under its feet only ever falls: {feet:?}"
    );
    assert!(
        feet.windows(2)
            .filter(|pair| pair[1] < pair[0] - 1e-9)
            .count()
            >= 2,
        "and it falls in steps, not in one glide: {feet:?}"
    );
    let bottom = feet.last().copied().expect("the descent takes ticks");
    assert!(
        (bottom - (start - 1.0)).abs() < 1e-9,
        "it ends a block lower: {bottom} from {start}"
    );
    step(&mut walker, &mut ground, 1);
    assert!(walker.climb.is_none(), "and the descent is over");
    assert_eq!(walker.height, 0.0);
}

/// A plain ledge is still a drop: only a flight of stairs is walked down.
#[test]
fn walking_off_a_plain_ledge_is_still_a_drop() {
    let mut ground = ground_from(&["00111", "00111", "00111"]);
    let walker = walk_down_stairs(&mut ground);
    assert!(
        walker.climb.is_none(),
        "there are no steps to walk down off a plain block"
    );
}

fn flight_with_open_sides() -> CellGround {
    let mut ground = ground_from(&["00000", "00111", "00000"]);
    if let Some(column) = ground.columns.get_mut(&WorldCoord { x: 2, y: 1 }) {
        column.surface = TerrainMaterial::Stairs;
    }
    for coord in [WorldCoord { x: 1, y: 1 }, WorldCoord { x: 3, y: 1 }] {
        if let Some(column) = ground.columns.get_mut(&coord) {
            column.surface = TerrainMaterial::Path;
        }
    }
    ground
}

fn walk_into_flight_side(ground: &mut CellGround) -> Walker {
    let mut walker = C.spawn(&*ground, GridPoint { x: 2.0, y: 0.0 });
    walker.walk = ScreenDirections {
        left: true,
        up: true,
        ..Default::default()
    }
    .on_ground();
    walker
}

/// Falling onto a corner with a fat obstacle in the lateral block must not wedge the walker: it
/// lands (the rounded cell is clear), the overlap it fell into may not deepen further in any axis,
/// but sliding or stepping out must pass, otherwise it is frozen for good.
#[test]
fn a_walker_dropped_at_a_corner_beside_an_obstacle_walks_out_of_it() {
    let mut ground = ground_from(&["00000", "00000", "00000"]);
    ground
        .obstacles
        .insert(WorldCoord { x: 3, y: 0 }, vec![obstacle(1.0)]);
    let mut walker = C.spawn(&ground, GridPoint { x: 2.5, y: 0.5 });
    walker.elevation = 0.0;
    walker.height = 2.0;
    walker.vertical_speed = Some(0.0);
    for _ in 0..60 {
        step(&mut walker, &mut ground, 1);
        if walker.vertical_speed.is_none() && walker.height == 0.0 {
            break;
        }
    }
    assert!(
        walker.vertical_speed.is_none() && walker.height == 0.0,
        "it lands beside the obstacle"
    );
    assert_eq!(walker.elevation, 0.0);

    walker.walk = ScreenDirections {
        left: true,
        ..Default::default()
    }
    .on_ground();
    for _ in 0..10 {
        step(&mut walker, &mut ground, 1);
    }
    assert!(
        walker.x < 2.0,
        "it walks out of the corner back along the face, not frozen: x = {}",
        walker.x
    );
    assert_eq!(walker.elevation, 0.0);
}

/// The corner where the foot's low side meets the flight: falling straight into it leaves the body
/// overlapping the flight below its rim, which the side wall forbids the body from entering.
#[test]
fn a_walker_dropped_on_a_flights_corner_walks_back_off_it() {
    let mut ground = ground_from(&["00000", "01000", "00000"]);
    ground
        .columns
        .get_mut(&WorldCoord { x: 1, y: 1 })
        .unwrap()
        .surface = TerrainMaterial::Stairs;
    ground
        .columns
        .get_mut(&WorldCoord { x: 1, y: 0 })
        .unwrap()
        .surface = TerrainMaterial::Path;
    let mut walker = C.spawn(&ground, GridPoint { x: 1.5, y: 0.5 });
    walker.elevation = 0.0;
    walker.height = 2.0;
    walker.vertical_speed = Some(0.0);
    for _ in 0..60 {
        step(&mut walker, &mut ground, 1);
        if walker.vertical_speed.is_none() && walker.height == 0.0 {
            break;
        }
    }
    assert!(
        walker.vertical_speed.is_none() && walker.height == 0.0,
        "it lands on the low cell's top"
    );
    assert_eq!(walker.elevation, 0.0, "on the foot's level");

    walker.walk = ScreenDirections {
        left: true,
        ..Default::default()
    }
    .on_ground();
    for _ in 0..10 {
        step(&mut walker, &mut ground, 1);
    }
    assert!(
        (walker.x - 1.5).abs() < 1e-9,
        "the side is still a wall from the corner: x = {}",
        walker.x
    );
    assert!(
        walker.climb.is_none(),
        "it does not climb the side of the flight"
    );

    walker.walk = ScreenDirections {
        right: true,
        ..Default::default()
    }
    .on_ground();
    for _ in 0..10 {
        step(&mut walker, &mut ground, 1);
    }
    assert!(
        walker.x > 2.0,
        "it walks out of the corner instead of freezing in it: x = {}",
        walker.x
    );
    assert_eq!(walker.elevation, 0.0);
}

/// Entering a flight off to the side, the sideways slide onto its centreline is walked like any
/// other part of the steps — mostly in the first stretch of the flight — and the rest of it is
/// taken on the centre.
#[test]
fn a_walker_entering_a_flight_off_centre_walks_onto_its_centreline() {
    let mut ground = stairs_ground();
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.35 });
    walker.walk = ScreenDirections {
        up: true,
        right: true,
        ..Default::default()
    }
    .on_ground();
    for _ in 0..40 {
        step(&mut walker, &mut ground, 1);
        if walker.climb.is_some() {
            break;
        }
    }
    for _ in 0..(C.stairs.ticks / 2) {
        step(&mut walker, &mut ground, 1);
    }
    assert!(
        (walker.y - 1.0).abs() < 1e-9,
        "it walks onto the middle of the stairs, it does not slide alongside them: {}",
        walker.y
    );
}

/// Coming down the top, the same sideways slide is walked back onto the centreline in the first
/// stretch of the descent, so the rest is taken on the centre.
#[test]
fn a_walker_descending_a_flight_off_centre_walks_onto_its_centreline() {
    let mut ground = stairs_ground();
    let mut walker = C.spawn(&ground, GridPoint { x: 4.0, y: 1.35 });
    walker.walk = ScreenDirections {
        down: true,
        left: true,
        ..Default::default()
    }
    .on_ground();
    for _ in 0..80 {
        step(&mut walker, &mut ground, 1);
        if walker.climb.is_some() {
            break;
        }
    }
    assert!(walker.climb.is_some_and(|climb| climb.stairs));
    for _ in 0..(C.stairs.ticks / 2) {
        step(&mut walker, &mut ground, 1);
    }
    assert!(
        (walker.y - 1.0).abs() < 1e-9,
        "it walks onto the middle of the stairs on the way down: {}",
        walker.y
    );
}

/// A walker who lands on a flight and stands still, floating above its steps, is pushed off toward
/// its foot: the game walks him there as a shove — never as a stairs descent — and he drops off the
/// far ledge of the flight as a fall onto the lower path.
#[test]
fn a_walker_floating_on_a_flight_is_pushed_off_as_a_fall() {
    let mut ground = stairs_ground();
    let mut walker = C.spawn(&ground, GridPoint { x: 2.0, y: 1.0 });
    assert_eq!(walker.elevation, 1.0);
    for _ in 0..80 {
        step(&mut walker, &mut ground, 1);
        assert!(
            walker.climb.is_none(),
            "a floating walker is never started down the steps: {}",
            walker.x
        );
    }
    assert_eq!(
        walker.elevation, 0.0,
        "he drops onto the lower path, not floats forever: {}",
        walker.x
    );
    assert_eq!(walker.height, 0.0, "and lands");
    assert_eq!(walker.vertical_speed, None);
}

/// Standing on the last tread flush with the top is the normal place to stand: the walker is not
/// floating there, and the game leaves him alone no matter how long he waits.
#[test]
fn a_walker_standing_on_the_last_tread_is_not_pushed() {
    let mut ground = stairs_ground();
    let mut walker = C.spawn(&ground, GridPoint { x: 2.4, y: 1.0 });
    assert_eq!(walker.elevation, 1.0);
    for _ in 0..40 {
        step(&mut walker, &mut ground, 1);
        assert!(walker.climb.is_none());
    }
    assert_eq!(walker.elevation, 1.0, "he stays on the last tread");
    assert!(
        (walker.x - 2.4).abs() < 1e-9,
        "and does not move: {}",
        walker.x
    );
}

/// What the foot is for going up, the descent edge is for coming down, all at the top: a flight is
/// only ever entered along its axis, never from a side, at any height.
#[test]
fn a_flight_is_a_wall_from_its_sides_at_the_top() {
    let mut ground = stairs_ground();
    let mut walker = C.spawn(&ground, GridPoint { x: 2.0, y: 0.0 });
    walker.walk = ScreenDirections {
        up: true,
        left: true,
        ..Default::default()
    }
    .on_ground();
    for _ in 0..40 {
        step(&mut walker, &mut ground, 1);
        assert!(
            walker.climb.is_none(),
            "there are no steps in from the side of the top face"
        );
    }
    assert_eq!(
        walker.elevation, 1.0,
        "it stays on the plateau, not on the flight"
    );
    assert!(
        walker.y < 0.5 - C.body.radius + 1e-9,
        "it stops against the side as against any block: {}",
        walker.y
    );
}

/// A flight is taken from its foot, never over its sides: from the side it is a wall like any other
/// block.
#[test]
fn a_flight_is_a_wall_from_its_sides() {
    let mut ground = flight_with_open_sides();
    let mut walker = walk_into_flight_side(&mut ground);
    for _ in 0..40 {
        step(&mut walker, &mut ground, 1);
        assert!(
            walker.climb.is_none(),
            "there are no steps up the side of a flight"
        );
    }
    assert_eq!(walker.elevation, 0.0, "it never gets up the side");
    assert!(
        walker.y < 0.5 - C.body.radius + 1e-9,
        "it stops against the side as against any block: {}",
        walker.y
    );
}

/// From its foot the flight is walked up, straight up the steps whatever way the walker came.
#[test]
fn a_flight_is_climbed_from_its_foot() {
    let mut ground = flight_with_open_sides();
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.0 });
    walker.walk = ScreenDirections {
        right: true,
        up: true,
        ..Default::default()
    }
    .on_ground();
    for _ in 0..40 {
        step(&mut walker, &mut ground, 1);
        if walker.climb.is_some() {
            break;
        }
    }
    let climb = walker.climb.expect("the flight is walked up");
    assert!(climb.stairs);
    assert!(
        (climb.direction.x - 1.0).abs() < 1e-9 && climb.direction.y.abs() < 1e-9,
        "it walks up the way the flight climbs: {:?}",
        climb.direction
    );
}

/// The side of a flight is cleared the way any block is: with a double jump.
#[test]
fn a_flight_side_is_cleared_with_a_double_jump() {
    let mut ground = flight_with_open_sides();
    let mut walker = walk_into_flight_side(&mut ground);
    walker.jump_held = true;
    C.jump(&mut walker);
    step(&mut walker, &mut ground, 4);
    C.jump(&mut walker);
    step(&mut walker, &mut ground, 4);
    assert!(
        walker.elevation + walker.height >= 1.0,
        "two jumps carry it over the top of the flight: {}",
        walker.elevation + walker.height
    );
    walker.walk = ScreenDirections::default().on_ground();
    for _ in 0..40 {
        step(&mut walker, &mut ground, 1);
        if walker.vertical_speed.is_none() {
            break;
        }
    }
    assert_eq!(
        column_of(GridPoint {
            x: walker.x,
            y: walker.y
        }),
        WorldCoord { x: 2, y: 1 },
        "it lands on the flight"
    );
    assert_eq!(walker.elevation, 1.0, "on its top");
    assert_eq!(walker.height, 0.0);
}

/// Runs the walker along +x on a strip of `material` for `ticks` ticks, then lets go of the keys for
/// `coast` more, and says how far it slid after letting go.
fn slide_after_release(material: TerrainMaterial, ticks: usize, coast: usize) -> f64 {
    let mut ground = CellGround::new();
    for x in 0..40 {
        for y in 0..3 {
            ground.columns.insert(
                WorldCoord { x, y },
                TerrainColumn {
                    coord: WorldCoord { x, y },
                    elevation: 0,
                    surface: material,
                    walkable: true,
                },
            );
        }
    }
    let mut walker = C.spawn(&ground, GridPoint { x: 2.0, y: 1.0 });
    walker.walk = GridPoint { x: 1.0, y: 0.0 };
    for _ in 0..ticks {
        step(&mut walker, &mut ground, 1);
    }
    let released = walker.x;
    walker.walk = GridPoint { x: 0.0, y: 0.0 };
    for _ in 0..coast {
        step(&mut walker, &mut ground, 1);
    }
    walker.x - released
}

#[test]
fn the_walker_slides_further_on_ice_than_on_grass() {
    let grass = slide_after_release(TerrainMaterial::Grass, 30, 60);
    let ice = slide_after_release(TerrainMaterial::Ice, 30, 60);
    assert!(ice > grass * 2.0, "ice {ice} grass {grass}");
}

/// A pit at (2, 2) two blocks deep inside a ring of high ground.
fn deep_pit() -> CellGround {
    ground_from(&["33333", "33333", "33033", "33333", "33333"])
}

#[test]
fn a_walker_boxed_into_a_pit_it_cannot_climb_out_of_is_put_back_where_it_jumped() {
    let mut ground = deep_pit();
    let mut walker = C.spawn(&ground, GridPoint { x: 2.0, y: 2.0 });
    walker.launch = WalkerPosition {
        x: 1.0,
        y: 2.0,
        elevation: 3.0,
        ..WalkerPosition::default()
    };
    walker.walk = GridPoint { x: 1.0, y: 0.0 };
    for _ in 0..(C.rescue.boxed_ticks + 5) {
        step(&mut walker, &mut ground, 1);
    }
    assert_eq!(walker.elevation, 3.0);
    assert!(walker.x < 1.6);
}

#[test]
fn a_walker_walking_into_a_wall_with_open_ground_beside_it_is_not_moved() {
    let mut ground = ground_from(&["00000", "00000", "00000", "00000", "00000"]);
    ground
        .obstacles
        .insert(WorldCoord { x: 3, y: 2 }, vec![obstacle(1.0)]);
    let mut walker = C.spawn(&ground, GridPoint { x: 2.0, y: 2.0 });
    walker.walk = GridPoint { x: 1.0, y: 0.0 };
    for _ in 0..(C.rescue.boxed_ticks * 3) {
        step(&mut walker, &mut ground, 1);
    }
    assert!((walker.x - 2.0).abs() < 0.6);
}

/// The engine's own actor, which does not climb ledges, walking along `+x` from the first column.
fn walk_along(row: &str, ticks: u32) -> Walker {
    let ground = ground_from(&[row, row, row]);
    let mut walker = WalkerConfig::DEFAULT.spawn(&ground, GridPoint { x: 0.0, y: 1.0 });
    walker.walk = GridPoint { x: 1.0, y: 0.0 };
    step_walker(&mut walker, &ground, ticks);
    walker
}

#[test]
fn a_ledge_and_a_shore_are_walls_by_default() {
    let edge = 2.5 - C.body.radius;
    for row in ["000111", "000~~~"] {
        let walker = walk_along(row, 100);
        assert!(walker.x > edge - 0.2 && walker.x <= edge, "{}", walker.x);
        assert!(walker.climb.is_none());
    }
}

#[test]
fn a_walk_off_a_ledge_drops_to_the_ground_below() {
    let walker = walk_along("110000000000000", 60);
    assert_eq!((walker.elevation, walker.height), (0.0, 0.0));
    assert_eq!(walker.feedback.landings, 1);
    assert!(walker.feedback.impact > 0.0);
}

#[test]
fn a_fall_out_of_the_world_ends_on_the_last_ground() {
    let mut ground = ground_from(&["000", "000", "000"]);
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.0 });
    step(&mut walker, &mut ground, 1);
    walker.x = 9.0;
    walker.height = 1.0;
    step(&mut walker, &mut ground, 30);
    assert_eq!((walker.x, walker.height), (1.0, 0.0));
}

#[test]
fn a_running_actor_slows_down_to_a_walk() {
    let mut ground = ground_from(&["0".repeat(60).as_str()]);
    let mut walker = C.spawn(&ground, GridPoint { x: 0.0, y: 0.0 });
    walker.walk = GridPoint { x: 1.0, y: 0.0 };
    walker.running = true;
    step(&mut walker, &mut ground, 20);
    assert!((walker.velocity.x - C.run_step()).abs() < 1e-9);
    walker.running = false;
    step(&mut walker, &mut ground, 20);
    assert!((walker.velocity.x - C.walk_step()).abs() < 1e-9);
    walker.walk.x = -1.0;
    step(&mut walker, &mut ground, 20);
    assert!((walker.velocity.x + C.walk_step()).abs() < 1e-9);
}

#[test]
fn a_roof_stops_a_jump_from_below() {
    let mut ground = ground_from(&["000", "000", "000"]);
    let roof = Obstacle {
        elevation: Some(0.65),
        height: Some(0.2),
        ..Obstacle::WALL
    };
    ground
        .obstacles
        .insert(WorldCoord { x: 1, y: 1 }, vec![roof]);
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.0 });
    C.jump(&mut walker);
    step(&mut walker, &mut ground, 1);
    assert_eq!(walker.feedback.rejected, Some(BlockReason::Ceiling));
    assert_eq!(walker.feedback.jumps, 0);
    assert!((walker.feet() + C.body.height - 0.65).abs() < 1e-9);
}

#[test]
fn a_small_corner_is_walked_around() {
    let mut ground = ground_from(&["00000", "00000", "00000"]);
    ground
        .obstacles
        .insert(WorldCoord { x: 2, y: 1 }, vec![Obstacle::WALL]);
    let edge = 0.5 - C.body.radius;
    let mut walker = C.spawn(
        &ground,
        GridPoint {
            x: 1.0,
            y: edge + 0.02,
        },
    );
    walker.walk = GridPoint { x: 1.0, y: 0.0 };
    step(&mut walker, &mut ground, 60);
    assert!(walker.x > 2.0 && walker.y < edge, "{walker:?}");
    let mut walker = C.spawn(&ground, GridPoint { x: 2.52, y: 1.9 });
    walker.x = 2.5 + C.body.radius - 0.02;
    walker.walk = GridPoint { x: 0.0, y: -1.0 };
    step(&mut walker, &mut ground, 60);
    assert!(walker.y < 1.0 && walker.x > 2.69, "{walker:?}");
}

#[test]
fn a_press_just_before_landing_jumps_again() {
    let mut ground = ground_from(&["000", "000", "000"]);
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.0 });
    walker.air_jumps = 0;
    walker.height = 0.05;
    walker.vertical_speed = Some(-0.2);
    C.jump(&mut walker);
    step(&mut walker, &mut ground, 1);
    assert_eq!((walker.feedback.landings, walker.feedback.jumps), (1, 1));
    assert_eq!(walker.vertical_speed, Some(C.jump.take_off_speed()));
}

#[test]
fn a_press_in_the_air_with_no_jumps_left_is_rejected() {
    let mut ground = ground_from(&["000", "000", "000"]);
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.0 });
    walker.height = 5.0;
    walker.vertical_speed = Some(0.0);
    walker.air_jumps = 0;
    C.jump(&mut walker);
    step(&mut walker, &mut ground, 2);
    assert_eq!(walker.feedback.rejected, Some(BlockReason::Airborne));
}

#[test]
fn a_press_on_a_climb_is_rejected() {
    let mut ground = stairs_ground();
    let mut walker = walk_onto_stairs(&mut ground);
    C.jump(&mut walker);
    step(&mut walker, &mut ground, 1);
    assert_eq!(walker.feedback.rejected, Some(BlockReason::Climbing));
}

#[test]
fn a_ledge_is_climbed_to_its_top() {
    let mut ground = ground_from(&["00111", "00111", "00111"]);
    let mut walker = walk_onto_stairs(&mut ground);
    assert!(walker.ledge_progress(1.0).is_some());
    step(&mut walker, &mut ground, C.ledge.ticks as u32 + 1);
    assert_eq!((walker.elevation, walker.height), (1.0, 0.0));
}

#[test]
fn a_ledge_with_something_near_its_edge_is_climbed_short() {
    let mut ground = ground_from(&["00111", "00111", "00111"]);
    let post = Obstacle {
        side: Some(0.9),
        ..Obstacle::WALL
    };
    ground
        .obstacles
        .insert(WorldCoord { x: 2, y: 1 }, vec![post]);
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.0 });
    walker.walk = GridPoint { x: 1.0, y: 0.0 };
    step(&mut walker, &mut ground, 60);
    assert!(walker.feet() < 1.0, "there is no room on top");
}

#[test]
fn an_actor_at_rest_costs_one_tick() {
    let mut ground = ground_from(&["0"]);
    let mut walker = C.spawn(&ground, GridPoint { x: 0.0, y: 0.0 });
    walker.feedback.landing_ticks = 3;
    step(&mut walker, &mut ground, 100);
    assert_eq!(walker.feedback.landing_ticks, 2);
}

#[test]
fn an_edge_is_still_an_edge_a_moment_later() {
    let mut ground = ground_from(&["110000", "110000", "110000"]);
    let mut walker = C.spawn(&ground, GridPoint { x: 1.0, y: 1.0 });
    walker.air_jumps = 0;
    walker.walk = GridPoint { x: 1.0, y: 0.0 };
    while !walker.is_airborne() {
        step(&mut walker, &mut ground, 1);
    }
    C.jump(&mut walker);
    step(&mut walker, &mut ground, 1);
    assert_eq!(walker.feedback.jumps, 1);
    assert!(!walker.feedback.air_jump);
}
