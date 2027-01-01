use std::collections::HashMap;

use super::*;
use crate::actors::{Obstacle, RenderPosition};
use crate::creatures::{CreatureMotion, FleeConfig, HopConfig, LookRule, StepConfig};
use crate::terrain::{TerrainColumn, TerrainMaterial};

/// The species of these tests.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::creatures) enum Beast {
    /// Scuttles sideways over level ground.
    Crab,
    /// Hops, and never leaves its level.
    Rabbit,
    /// Shy.
    Chicken,
    /// Climbs and takes stairs, and does not turn back.
    Goat,
}

impl Species for Beast {
    fn wander(&self) -> WanderConfig {
        match self {
            Self::Crab => WanderConfig {
                speed: 1.8,
                leash: 4,
                sideways: true,
                ..WanderConfig::DEFAULT
            },
            Self::Rabbit => WanderConfig {
                speed: 1.6,
                drops: false,
                hop: Some(HopConfig::DEFAULT),
                ..WanderConfig::DEFAULT
            },
            Self::Chicken => WanderConfig {
                speed: 0.9,
                flee: Some(FleeConfig::DEFAULT),
                ..WanderConfig::DEFAULT
            },
            Self::Goat => walker_gait(),
        }
    }

    fn body(&self) -> (f64, f64) {
        (0.24, 0.25)
    }

    fn looks(&self) -> LookRule {
        LookRule {
            tints: &[0xff_ff_ff, 0xff_e4_cc, 0xe4_b4_ac],
            scale: (0.8, 1.15),
        }
    }
}

/// A gait that takes every kind of step.
pub(in crate::creatures) fn walker_gait() -> WanderConfig {
    WanderConfig {
        climbs: true,
        turns_back: false,
        ..WanderConfig::DEFAULT
    }
}

/// A goat born on `home`.
fn walker(id: u64, home: WorldCoord, elevation: i32) -> Creature<Beast> {
    Creature::new(Beast::Goat, id, home, elevation)
}

#[derive(Default)]
pub(in crate::creatures) struct CellGround {
    columns: HashMap<WorldCoord, TerrainColumn>,
    occupancy: HashMap<WorldCoord, Vec<Obstacle>>,
}

impl Ground for CellGround {
    fn column_at(&self, x: i32, y: i32) -> Option<TerrainColumn> {
        self.columns.get(&WorldCoord { x, y }).copied()
    }
    fn obstacles_at(&self, x: i32, y: i32) -> Vec<Obstacle> {
        self.occupancy
            .get(&WorldCoord { x, y })
            .cloned()
            .unwrap_or_default()
    }
}

/// Ground from rows of characters: a digit is grass at that level, `~` water, `s` stairs, `.` sand
/// at level 0, `T` grass with a tree on it and a space no ground at all.
pub(in crate::creatures) fn ground_from(rows: &[&str]) -> CellGround {
    let mut ground = CellGround::default();
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate() {
            if ch == ' ' {
                continue;
            }
            let coord = WorldCoord {
                x: x as i32,
                y: y as i32,
            };
            let surface = match ch {
                '~' => TerrainMaterial::Water,
                's' => TerrainMaterial::Stairs,
                '.' => TerrainMaterial::Sand,
                _ => TerrainMaterial::Grass,
            };
            ground.columns.insert(
                coord,
                TerrainColumn {
                    coord,
                    elevation: ch.to_digit(10).map_or(0, |level| level as i32),
                    surface,
                    walkable: ch != '~',
                },
            );
            if ch == 'T' {
                ground.occupancy.insert(
                    coord,
                    vec![Obstacle {
                        walkable: false,
                        height: Some(2.0),
                        elevation: Some(0.0),
                        side: Some(0.15),
                        centre: None,
                    }],
                );
            }
        }
    }
    ground
}

/// Lays a road over `cells`, each a column, its level and whether it is a flight of stairs.
fn pave(ground: &mut CellGround, cells: &[(i32, i32, i32, bool)]) {
    for &(x, y, elevation, stairs) in cells {
        let coord = WorldCoord { x, y };
        ground.columns.insert(
            coord,
            TerrainColumn {
                coord,
                elevation,
                surface: if stairs {
                    TerrainMaterial::Stairs
                } else {
                    TerrainMaterial::Path
                },
                walkable: true,
            },
        );
    }
}

fn walk_out(creature: &mut Creature<Beast>, ground: &CellGround) -> Vec<RenderPosition> {
    let mut poses = Vec::new();
    while creature.step.is_some() {
        step_creature(creature, ground, nobody);
        poses.push(creature.pose());
        assert!(poses.len() < 200);
    }
    poses
}

fn cell(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

fn nobody(_: WorldCoord) -> bool {
    false
}

fn ready(home: WorldCoord) -> Creature<Beast> {
    let mut creature = walker(7, home, 0);
    creature.rest_ticks = 0;
    creature
}

#[test]
fn stands_only_on_dry_level_free_ground() {
    let ground = ground_from(&["0~s", "T1 "]);
    assert!(can_settle_on(&ground, cell(0, 0), None));
    assert!(!can_settle_on(&ground, cell(1, 0), None));
    assert!(!can_settle_on(&ground, cell(2, 0), None));
    assert!(!can_settle_on(&ground, cell(0, 1), None));
    assert!(can_settle_on(&ground, cell(1, 1), None));
    assert!(!can_settle_on(&ground, cell(1, 1), Some(0)));
    assert!(!can_settle_on(&ground, cell(2, 1), None));
}

#[test]
fn walks_level_ground_but_not_water_cliffs_or_past_its_leash() {
    let ground = ground_from(&["020", "0~0", "000"]);
    let creature = ready(cell(0, 0));
    assert!(plan_step(&creature, (1, 0), &ground, nobody).is_none());
    assert_eq!(
        plan_step(&creature, (0, 1), &ground, nobody).map(|step| step.kind),
        Some(CreatureMove::Walk)
    );
    assert!(plan_step(&creature, (1, 1), &ground, nobody).is_none());
    assert!(plan_step(&creature, (-1, 0), &ground, nobody).is_none());

    let mut far = ready(cell(0, 0));
    far.home = cell(0, -walker_gait().leash);
    assert!(plan_step(&far, (1, 0), &ground_from(&["00"]), nobody).is_some());
    assert!(plan_step(&far, (0, 1), &ground, nobody).is_none());
}

#[test]
fn a_diagonal_does_not_cut_a_closed_corner_nor_change_level() {
    let open = ground_from(&["00", "00"]);
    let corner = ground_from(&["0T", "00"]);
    let step_up = ground_from(&["00", "01"]);
    let creature = ready(cell(0, 0));
    assert!(plan_step(&creature, (1, 1), &open, nobody).is_some());
    assert!(plan_step(&creature, (1, 1), &corner, nobody).is_none());
    assert!(plan_step(&creature, (1, 1), &step_up, nobody).is_none());
}

#[test]
fn does_not_step_into_a_taken_cell() {
    let ground = ground_from(&["00"]);
    let creature = ready(cell(0, 0));
    assert!(plan_step(&creature, (1, 0), &ground, |at| at == cell(1, 0)).is_none());
}

#[test]
fn rests_before_it_sets_off() {
    let ground = ground_from(&["000", "000", "000"]);
    let mut creature = walker(7, cell(1, 1), 0);
    creature.rest_ticks = 3;
    for _ in 0..3 {
        step_creature(&mut creature, &ground, nobody);
        assert_eq!(creature.motion(), CreatureMotion::Idle);
    }
    step_creature(&mut creature, &ground, nobody);
    assert_eq!(creature.motion(), CreatureMotion::Walking);
}

#[test]
fn walks_a_cell_at_its_pace_and_lands_on_the_centre() {
    let ground = ground_from(&["00"]);
    let mut creature = ready(cell(0, 0));
    step_creature(&mut creature, &ground, nobody);
    assert_eq!(creature.step.map(|step| step.heading), Some((1, 0)));
    assert_eq!(creature.direction, GridPoint { x: 1.0, y: 0.0 });
    step_creature(&mut creature, &ground, nobody);
    assert!((creature.position().x - WanderConfig::DEFAULT.step()).abs() < 1e-12);
    assert!((creature.render_pose(0.5).x - WanderConfig::DEFAULT.step() / 2.0).abs() < 1e-12);
    let ticks = 1 + walk_out(&mut creature, &ground).len() as i32;
    assert_eq!(ticks, (1.0 / WanderConfig::DEFAULT.step()).ceil() as i32);
    assert_eq!(creature.cell, cell(1, 0));
    assert_eq!(creature.position(), GridPoint { x: 1.0, y: 0.0 });
    assert!(
        creature.rest_ticks >= walker_gait().rest_ticks.0
            && creature.rest_ticks <= walker_gait().rest_ticks.1
    );
}

#[test]
fn a_boxed_in_character_waits_and_tries_again() {
    let ground = ground_from(&["~~~", "~0~", "~~~"]);
    let mut creature = ready(cell(1, 1));
    step_creature(&mut creature, &ground, nobody);
    assert_eq!(creature.motion(), CreatureMotion::Idle);
    assert_eq!(creature.rest_ticks, StepConfig::DEFAULT.blocked_rest_ticks);
}

#[test]
fn climbs_a_block_one_higher_and_no_more() {
    let ground = ground_from(&["012"]);
    let mut creature = ready(cell(0, 0));
    let step = plan_step(&creature, (1, 0), &ground, nobody).expect("a block one higher");
    assert_eq!((step.kind, step.rise), (CreatureMove::Climb, 1));
    assert!(plan_step(&ready(cell(0, 0)), (1, 0), &ground_from(&["02"]), nobody).is_none());

    creature.step = Some(step);
    let poses = walk_out(&mut creature, &ground);
    assert_eq!((creature.cell, creature.elevation), (cell(1, 0), 1));
    assert_eq!(creature.pose().elevation, 1.0);
    let mut before = 0.0;
    for pose in &poses {
        assert!(pose.elevation >= before - 1e-12 && pose.elevation <= 1.0 + 1e-12);
        assert!(pose.x >= -1e-12 && pose.x <= 1.0 + 1e-12);
        before = pose.elevation;
    }
    assert!(
        poses
            .iter()
            .any(|pose| pose.elevation > 0.2 && pose.x < 0.5)
    );
}

#[test]
fn the_pull_of_a_climb_is_the_only_part_that_climbs() {
    let mut creature = ready(cell(0, 0));
    creature.step = Some(CreatureStep {
        heading: (1, 0),
        kind: CreatureMove::Climb,
        rise: 1,
        hop: false,
    });
    assert_eq!(creature.motion(), CreatureMotion::Walking);
    assert!(creature.climbing().is_none());
    creature.progress = 0.5;
    assert_eq!(creature.motion(), CreatureMotion::Climbing);
    assert!(
        creature
            .climbing()
            .is_some_and(|pull| pull > 0.0 && pull < 1.0)
    );
    creature.progress = 0.99;
    assert_eq!(creature.motion(), CreatureMotion::Walking);

    let steps = StepConfig::DEFAULT;
    let (start, end) = (steps.climb_at(0.0), steps.climb_at(1.0));
    assert_eq!(start.advance, 0.0);
    assert!((end.advance - 1.0).abs() < 1e-9 && end.rise == 1.0);
}

#[test]
fn drops_off_a_block_onto_ground_one_lower_and_no_more() {
    let ground = ground_from(&["10"]);
    let mut creature = walker(7, cell(0, 0), 1);
    creature.rest_ticks = 0;
    let step = plan_step(&creature, (1, 0), &ground, nobody).expect("ground one lower");
    assert_eq!((step.kind, step.rise), (CreatureMove::Drop, -1));
    let mut high = walker(7, cell(0, 0), 2);
    high.rest_ticks = 0;
    assert!(plan_step(&high, (1, 0), &ground_from(&["20"]), nobody).is_none());
    assert!(plan_step(&creature, (1, 0), &ground_from(&["1~"]), nobody).is_none());

    creature.step = Some(step);
    let poses = walk_out(&mut creature, &ground);
    assert_eq!((creature.cell, creature.elevation), (cell(1, 0), 0));
    assert_eq!(creature.pose().height, 0.0);
    let mut feet = 1.0;
    let mut fell = false;
    for pose in &poses {
        let now = pose.elevation + pose.height;
        assert!(now <= feet + 1e-12 && now >= -1e-12);
        if pose.x < StepConfig::DEFAULT.drop_edge - 1e-9 {
            assert_eq!(now, 1.0);
        }
        fell |= pose.height > 0.0 && pose.elevation == 0.0;
        feet = now;
    }
    assert!(fell);
    assert_eq!(StepConfig::DEFAULT.fall_at(0.0), 0.0);
    assert_eq!(StepConfig::DEFAULT.fall_at(100.0), 1.0);
}

#[test]
fn a_falling_character_is_falling_and_drawn_between_ticks_without_a_jump() {
    let ground = ground_from(&["10"]);
    let mut creature = walker(7, cell(0, 0), 1);
    creature.step = plan_step(&creature, (1, 0), &ground, nobody);
    let mut seen_falling = false;
    while creature.step.is_some() {
        let before = creature.pose();
        step_creature(&mut creature, &ground, nobody);
        let now = creature.pose();
        let between = creature.render_pose(0.5);
        let (low, high) = (now.elevation + now.height, before.elevation + before.height);
        let feet = between.elevation + between.height;
        assert!(feet >= low - 1e-12 && feet <= high + 1e-12);
        assert!(between.height >= -1e-12);
        seen_falling |= creature.motion() == CreatureMotion::Falling;
    }
    assert!(seen_falling);
}

/// A road along `x`: level 0 on columns 0 and 1, a flight on column 2 and level 1 beyond.
fn flight() -> CellGround {
    let mut ground = ground_from(&["00011", "00011", "00011"]);
    pave(
        &mut ground,
        &[
            (0, 1, 0, false),
            (1, 1, 0, false),
            (2, 1, 1, true),
            (3, 1, 1, false),
            (4, 1, 1, false),
        ],
    );
    ground
}

#[test]
fn takes_a_flight_of_stairs_up_through_to_the_cell_beyond() {
    let ground = flight();
    let mut creature = ready(cell(1, 1));
    let step = plan_step(&creature, (1, 0), &ground, nobody).expect("the foot of a flight");
    assert_eq!(
        (step.kind, step.rise, step.span()),
        (CreatureMove::Stairs, 1, 2)
    );
    creature.step = Some(step);
    assert!(creature.claims(cell(2, 1)) && creature.claims(cell(3, 1)));
    let poses = walk_out(&mut creature, &ground);
    assert_eq!((creature.cell, creature.elevation), (cell(3, 1), 1));
    let mut before = 0.0;
    for pose in &poses {
        assert!(pose.elevation >= before - 1e-12 && pose.elevation <= 1.0 + 1e-12);
        if pose.x <= 1.5 {
            assert_eq!(pose.elevation, 0.0);
        }
        if pose.x >= 2.5 {
            assert_eq!(pose.elevation, 1.0);
        }
        before = pose.elevation;
    }
    assert!(poses.iter().any(|pose| pose.height > 0.0));
    assert_eq!(
        poses.len(),
        (2.0 / WanderConfig::DEFAULT.step()).ceil() as usize
    );
}

#[test]
fn takes_a_flight_of_stairs_down_from_the_cell_above() {
    let ground = flight();
    let mut creature = walker(7, cell(3, 1), 1);
    creature.rest_ticks = 0;
    let step = plan_step(&creature, (-1, 0), &ground, nobody).expect("the top of a flight");
    assert_eq!((step.kind, step.rise), (CreatureMove::Stairs, -1));
    creature.step = Some(step);
    let poses = walk_out(&mut creature, &ground);
    assert_eq!((creature.cell, creature.elevation), (cell(1, 1), 0));
    let mut before = 1.0;
    for pose in &poses {
        assert!(pose.elevation <= before + 1e-12 && pose.elevation >= -1e-12);
        before = pose.elevation;
    }
}

#[test]
fn a_flight_is_only_taken_along_its_axis_and_never_stood_on() {
    let ground = flight();
    assert!(!can_settle_on(&ground, cell(2, 1), None));
    let beside = ready(cell(2, 0));
    assert!(plan_step(&beside, (0, 1), &ground, nobody).is_none());
    let corner = ready(cell(1, 0));
    assert!(plan_step(&corner, (1, 1), &ground, nobody).is_none());
    let foot = ready(cell(1, 1));
    assert!(plan_step(&foot, (1, 0), &ground, |at| at == cell(3, 1)).is_none());
    assert!(plan_step(&foot, (1, 0), &ground, |at| at == cell(2, 1)).is_none());
}

#[test]
fn a_long_wander_stays_dry_on_solid_ground_and_near_home() {
    let rows = [
        "0000000000000000",
        "000~~00000T00000",
        "000~~00000000110",
        "0000000T00000110",
        "0000000000022000",
        "0000000000~~0000",
        "0000300000~~0000",
        "0000000000000000",
    ];
    let mut ground = ground_from(&rows);
    pave(
        &mut ground,
        &[(1, 5, 0, false), (2, 5, 1, true), (3, 5, 1, false)],
    );
    let mut creature = ready(cell(6, 4));
    let mut visited = std::collections::HashSet::new();
    let mut moves = Vec::new();
    for _ in 0..60_000 {
        let before = creature.pose();
        step_creature(&mut creature, &ground, nobody);
        visited.insert(creature.cell);
        if let Some(step) = creature.step {
            moves.push(step.kind);
        }
        assert!(can_settle_on(
            &ground,
            creature.cell,
            Some(creature.elevation)
        ));
        assert!(creature.elevation <= 2);
        assert!((creature.cell.x - creature.home.x).abs() <= walker_gait().leash);
        assert!((creature.cell.y - creature.home.y).abs() <= walker_gait().leash);
        let now = creature.pose();
        assert!((now.x - before.x).hypot(now.y - before.y) <= 0.3);
        assert!(now.height >= 0.0);
    }
    assert!(visited.len() > 20);
    for kind in [
        CreatureMove::Walk,
        CreatureMove::Climb,
        CreatureMove::Drop,
        CreatureMove::Stairs,
    ] {
        assert!(moves.contains(&kind), "never took a {kind:?}");
    }
}

#[test]
fn the_same_character_wanders_the_same_way() {
    let ground = ground_from(&["00000", "00100", "00000", "00000", "00000"]);
    let mut one = walker(42, cell(2, 2), 0);
    let mut other = walker(42, cell(2, 2), 0);
    for _ in 0..2_000 {
        step_creature(&mut one, &ground, nobody);
        step_creature(&mut other, &ground, nobody);
    }
    assert_eq!(one.cell, other.cell);
    assert_eq!(one.pose(), other.pose());
}

fn crab_at(home: WorldCoord, elevation: i32) -> Creature<Beast> {
    let mut crab = Creature::new(Beast::Crab, 7, home, elevation);
    crab.rest_ticks = 0;
    crab
}

#[test]
fn a_crab_never_climbs_a_block_nor_takes_stairs() {
    let crab = crab_at(cell(0, 0), 0);
    assert!(plan_step(&crab, (1, 0), &ground_from(&["01"]), nobody).is_none());
    assert!(plan_step(&ready(cell(0, 0)), (1, 0), &ground_from(&["01"]), nobody).is_some());

    let ground = flight();
    assert!(plan_step(&crab_at(cell(1, 1), 0), (1, 0), &ground, nobody).is_none());
    assert!(plan_step(&crab_at(cell(3, 1), 1), (-1, 0), &ground, nobody).is_none());
}

#[test]
fn a_crab_scuttles_level_ground_and_drops_off_a_block() {
    let crab = crab_at(cell(0, 0), 1);
    let ground = ground_from(&["110"]);
    assert_eq!(
        plan_step(&crab, (1, 0), &ground, nobody).map(|step| step.kind),
        Some(CreatureMove::Walk)
    );
    let mut edge = crab_at(cell(1, 0), 1);
    let step = plan_step(&edge, (1, 0), &ground, nobody).expect("a drop is open");
    assert_eq!((step.kind, step.rise), (CreatureMove::Drop, -1));
    edge.step = Some(step);
    walk_out(&mut edge, &ground);
    assert_eq!((edge.cell, edge.elevation), (cell(2, 0), 0));
}

#[test]
fn a_crab_scuttles_faster_on_a_shorter_leash() {
    let (villager, crab) = (walker_gait(), Beast::Crab.wander());
    assert!(crab.speed > villager.speed);
    assert!(crab.leash < villager.leash);
    let mut far = crab_at(cell(0, 0), 0);
    far.home = cell(-crab.leash, 0);
    assert!(plan_step(&far, (1, 0), &ground_from(&["00"]), nobody).is_none());
}

#[test]
fn a_crab_faces_across_its_way() {
    let crab = crab_at(cell(1, 1), 0);
    let ground = ground_from(&["000", "000", "000"]);
    let mut crab = crab;
    step_creature(&mut crab, &ground, nobody);
    let step = crab.step.expect("it sets off");
    let (dx, dy) = (f64::from(step.heading.0), f64::from(step.heading.1));
    assert!((crab.direction.x * dx + crab.direction.y * dy).abs() < 1e-12);
    assert!((crab.direction.x.hypot(crab.direction.y) - 1.0).abs() < 1e-12);
}

#[test]
fn a_crab_keeps_the_side_it_faced_and_otherwise_faces_the_camera() {
    let east = GridPoint { x: 1.0, y: 0.0 };
    let turned = facing_on(&Beast::Crab.wander(), (0, 1), east);
    assert_eq!(turned, GridPoint { x: 1.0, y: 0.0 });
    let back = facing_on(&Beast::Crab.wander(), (0, -1), east);
    assert_eq!(back, GridPoint { x: 1.0, y: 0.0 });
    let fresh = facing_on(&Beast::Crab.wander(), (1, 0), GridPoint { x: 1.0, y: 0.0 });
    assert!(fresh.x + fresh.y < 0.0);
    assert_eq!(
        facing_on(&walker_gait(), (0, 1), east),
        GridPoint { x: 0.0, y: 1.0 }
    );
}

#[test]
fn a_crab_that_meets_a_wall_turns_back() {
    let ground = ground_from(&["00001"]);
    let mut crab = crab_at(cell(2, 0), 0);
    crab.step = Some(CreatureStep {
        heading: (1, 0),
        kind: CreatureMove::Walk,
        rise: 0,
        hop: false,
    });
    crab.strides_left = 2;
    walk_out_one(&mut crab, &ground);
    assert_eq!(crab.cell, cell(3, 0));
    assert_eq!(crab.step.map(|step| step.heading), Some((-1, 0)));

    let mut villager = ready(cell(2, 0));
    villager.step = crab.step.map(|_| CreatureStep {
        heading: (1, 0),
        kind: CreatureMove::Walk,
        rise: 0,
        hop: false,
    });
    villager.strides_left = 2;
    walk_out_one(&mut villager, &ground);
    assert_eq!(
        villager.step.map(|step| step.kind),
        Some(CreatureMove::Climb)
    );
}

/// Steps `creature` until the step in flight ends and it is either resting or on a new one.
fn walk_out_one(creature: &mut Creature<Beast>, ground: &CellGround) {
    let from = creature.cell;
    for _ in 0..200 {
        step_creature(creature, ground, nobody);
        if creature.cell != from {
            return;
        }
    }
    panic!("the step never ended");
}

fn rabbit_at(home: WorldCoord, elevation: i32) -> Creature<Beast> {
    let mut rabbit = Creature::new(Beast::Rabbit, 7, home, elevation);
    rabbit.rest_ticks = 0;
    rabbit
}

#[test]
fn a_rabbit_keeps_to_its_own_level() {
    let ground = ground_from(&["101"]);
    let rabbit = rabbit_at(cell(1, 0), 0);
    assert!(plan_step(&rabbit, (1, 0), &ground, nobody).is_none());
    assert!(plan_step(&rabbit, (-1, 0), &ground, nobody).is_none());
    let on_top = rabbit_at(cell(0, 0), 1);
    assert!(plan_step(&on_top, (1, 0), &ground, nobody).is_none());
    assert!(plan_step(&crab_at(cell(0, 0), 1), (1, 0), &ground, nobody).is_some());

    let flight = flight();
    assert!(plan_step(&rabbit_at(cell(1, 1), 0), (1, 0), &flight, nobody).is_none());
}

#[test]
fn a_rabbit_hops_now_and_then_and_lands_where_it_was_going() {
    let rows = ["0000000000"; 10];
    let ground = ground_from(&rows);
    let mut rabbit = rabbit_at(cell(5, 5), 0);
    let hop = Beast::Rabbit.wander().hop.expect("a rabbit hops");
    let (mut hopped, mut walked, mut highest) = (0, 0, 0.0_f64);
    for _ in 0..40_000 {
        let before = rabbit.step;
        step_creature(&mut rabbit, &ground, nobody);
        let pose = rabbit.pose();
        assert_eq!(rabbit.elevation, 0);
        assert!(pose.height >= 0.0 && pose.height <= hop.height + 1e-9);
        highest = highest.max(pose.height);
        if let Some(step) = rabbit.step.filter(|step| Some(*step) != before) {
            assert_eq!(step.kind, CreatureMove::Walk);
            if step.hop {
                hopped += 1;
            } else {
                walked += 1;
            }
        }
        match rabbit.hopping() {
            Some(_) => assert_eq!(rabbit.motion(), CreatureMotion::Hopping),
            None => assert_ne!(rabbit.motion(), CreatureMotion::Hopping),
        }
    }
    assert!(
        hopped > 20 && walked > hopped,
        "{hopped} hops, {walked} walks"
    );
    assert!(highest > hop.height * 0.9);
}

#[test]
fn a_hop_rises_and_falls_over_its_step() {
    let mut rabbit = rabbit_at(cell(0, 0), 0);
    rabbit.step = Some(CreatureStep {
        heading: (1, 0),
        kind: CreatureMove::Walk,
        rise: 0,
        hop: true,
    });
    let height = |rabbit: &Creature<Beast>| rabbit.pose().height;
    assert_eq!(height(&rabbit), 0.0);
    // Two hops make the step: the top of the first is a quarter of the way along, its landing
    // half way, and the second hop goes up again.
    rabbit.progress = 0.25;
    let top = Beast::Rabbit.wander().hop.map(|hop| hop.height);
    assert_eq!(Some(height(&rabbit)), top);
    assert_eq!(rabbit.hopping(), Some(0.5));
    rabbit.progress = 0.5;
    assert!(height(&rabbit) < 1e-9);
    rabbit.progress = 0.75;
    assert_eq!(Some(height(&rabbit)), top);
    rabbit.progress = 0.125;
    assert!(height(&rabbit) > 0.0 && Some(height(&rabbit)) < top);
}

#[test]
fn a_crab_never_hops() {
    let rows = ["0000000"; 7];
    let ground = ground_from(&rows);
    let mut crab = crab_at(cell(3, 3), 0);
    for _ in 0..5_000 {
        step_creature(&mut crab, &ground, nobody);
        assert!(crab.step.is_none_or(|step| !step.hop));
        assert!(crab.hopping().is_none());
    }
}

#[test]
fn each_step_set_down_is_a_footfall() {
    let ground = ground_from(&["000", "000", "000"]);
    let mut creature = ready(cell(1, 1));
    assert_eq!(creature.footfalls, 0);
    for _ in 0..400 {
        let cell_before = creature.cell;
        let footfalls_before = creature.footfalls;
        step_creature(&mut creature, &ground, nobody);
        let landed = creature.cell != cell_before;
        assert_eq!(
            creature.footfalls,
            footfalls_before + u32::from(landed),
            "a footfall is counted exactly when a step reaches its cell"
        );
    }
    assert!(creature.footfalls > 0, "it strolled at least once");
}

fn chicken_at(home: WorldCoord) -> Creature<Beast> {
    let mut chicken = Creature::new(Beast::Chicken, 11, home, 0);
    chicken.rest_ticks = 100;
    chicken
}

#[test]
fn a_chicken_bolts_from_a_runner_even_in_the_middle_of_a_rest() {
    let ground = ground_from(&["000000000", "000000000", "000000000"]);
    let mut chicken = chicken_at(cell(4, 1));
    chicken.fright = Some(cell(3, 1));
    step_creature(&mut chicken, &ground, nobody);
    let step = chicken.step.expect("it bolts at once");
    assert!(step.heading.0 > 0, "away from the runner at its west");
    assert_eq!(
        chicken.speed(),
        Beast::Chicken.wander().flee.unwrap().step()
    );
    assert!(chicken.speed() > Beast::Chicken.wander().step());
    // It bolts several cells, heading on away from the runner.
    let bolt = Beast::Chicken.wander().flee.unwrap().cells;
    assert_eq!(chicken.strides_left, bolt - 1);
}

#[test]
fn a_chicken_that_is_not_scared_keeps_resting() {
    let ground = ground_from(&["000000000", "000000000", "000000000"]);
    let mut chicken = chicken_at(cell(4, 1));
    step_creature(&mut chicken, &ground, nobody);
    assert!(chicken.step.is_none());
    assert_eq!(chicken.speed(), Beast::Chicken.wander().step());
}

#[test]
fn a_cornered_chicken_stays_put() {
    // A runner right against it on the one open side of a dead end.
    let ground = ground_from(&["000"]);
    let mut chicken = chicken_at(cell(2, 0));
    chicken.fright = Some(cell(1, 0));
    step_creature(&mut chicken, &ground, nobody);
    assert!(chicken.step.is_none());
}

#[test]
fn a_chicken_never_runs_towards_the_runner() {
    let ground = ground_from(&["00000", "00000", "00000", "00000", "00000"]);
    for (cx, cy) in [(2, 2), (1, 1), (3, 2)] {
        let mut chicken = chicken_at(cell(cx, cy));
        chicken.fright = Some(cell(2, 0));
        step_creature(&mut chicken, &ground, nobody);
        if let Some(step) = chicken.step {
            let before = (cx - 2).pow(2) + cy.pow(2);
            let after = (cx + step.heading.0 - 2).pow(2) + (cy + step.heading.1).pow(2);
            assert!(after >= before, "{step:?} brings it closer");
        }
    }
}
