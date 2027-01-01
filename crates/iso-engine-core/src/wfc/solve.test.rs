use super::*;
use crate::footprint::{Footprint, FootprintAxis};
use crate::wfc::{ClusterRule, SimpleBlueprint};
use TerrainMaterial::{Grass, Sand, Water};

fn kind(id: &str, length: i32, surfaces: &[TerrainMaterial]) -> SimpleBlueprint {
    SimpleBlueprint {
        id: id.to_owned(),
        footprint: Footprint::new(length, 1, FootprintAxis::X),
        surfaces: surfaces.to_vec(),
    }
}

fn kinds() -> Vec<SimpleBlueprint> {
    vec![
        kind("house", 2, &[Grass]),
        kind("bush", 1, &[Grass]),
        kind("rock", 1, &[Grass, Sand]),
    ]
}

fn field(side: i32, surface: impl Fn(i32, i32) -> TerrainMaterial) -> Vec<TerrainColumn> {
    (0..side)
        .flat_map(|x| (0..side).map(move |y| (x, y)))
        .map(|(x, y)| TerrainColumn {
            coord: WorldCoord { x, y },
            elevation: 0,
            surface: surface(x, y),
            walkable: true,
        })
        .collect()
}

fn input<'a>(
    columns: &'a [TerrainColumn],
    blueprints: &'a [SimpleBlueprint],
    rules: &'a WfcRules,
    seed: u64,
) -> WfcInput<'a, SimpleBlueprint> {
    WfcInput {
        columns,
        blueprints,
        rules,
        seed,
        config: WfcConfig::DEFAULT,
    }
}

fn run<M: Material, B: Blueprint<M>>(mut solve: WfcSolve, input: WfcInput<'_, B, M>) -> Vec<Grown> {
    while !solve.advance(input) {}
    solve.finish()
}

fn cells(grown: &Grown, kinds: &[SimpleBlueprint]) -> Vec<WorldCoord> {
    kinds[grown.blueprint].footprint.cells(grown.anchor)
}

fn busy() -> WfcRules {
    WfcRules::new(4.0, [("house", 1.0), ("bush", 1.0), ("rock", 1.0)])
}

#[test]
fn a_seed_always_grows_the_same() {
    let (columns, kinds, rules) = (field(24, |_, _| Grass), kinds(), busy());
    let grow = |seed| solve_chunk(input(&columns, &kinds, &rules, seed));
    assert!(!grow(9).is_empty());
    assert_eq!(grow(9), grow(9));
    assert_ne!(grow(9), grow(10));
}

#[test]
fn nothing_overlaps_and_the_same_kind_keeps_its_gap() {
    let (columns, kinds, rules) = (field(24, |_, _| Grass), kinds(), busy());
    let apart = |config: WfcConfig| {
        let grown = solve_chunk(WfcInput {
            config,
            ..input(&columns, &kinds, &rules, 7)
        });
        let mut nearest = i32::MAX;
        for (index, one) in grown.iter().enumerate() {
            for other in &grown[index + 1..] {
                for a in cells(one, &kinds) {
                    for b in cells(other, &kinds) {
                        assert_ne!(a, b, "{one:?} and {other:?} overlap");
                        if one.blueprint == other.blueprint {
                            nearest = nearest.min((a.x - b.x).abs().max((a.y - b.y).abs()));
                        }
                    }
                }
            }
        }
        nearest
    };
    assert_eq!(apart(WfcConfig::DEFAULT), 2);
    let wide = WfcConfig {
        same_kind_gap: 4,
        ..WfcConfig::DEFAULT
    };
    assert_eq!(apart(wide), 5);
}

#[test]
fn each_kind_stands_on_its_own_ground() {
    let columns = field(20, |x, _| if x < 10 { Sand } else { Water });
    let (kinds, rules) = (kinds(), busy());
    let grown = solve_chunk(input(&columns, &kinds, &rules, 3));
    assert!(!grown.is_empty());
    assert!(
        grown
            .iter()
            .all(|one| one.blueprint == 2 && one.anchor.x < 10)
    );
}

#[test]
fn what_is_taken_or_excluded_is_left_alone() {
    let (columns, kinds, rules) = (field(16, |_, _| Grass), kinds(), busy());
    let input = input(&columns, &kinds, &rules, 11);
    let solve = WfcSolve::new(input)
        .with_occupied(input, |coord| coord.x < 8)
        .with_excluded(&[false, true]);
    let grown = run(solve, input);
    assert!(!grown.is_empty());
    assert!(
        grown
            .iter()
            .all(|one| one.anchor.x >= 8 && one.blueprint != 1)
    );
}

#[test]
fn a_kind_that_does_not_grow_is_never_listed() {
    struct Visitor;
    impl Blueprint for Visitor {
        fn id(&self) -> &str {
            "visitor"
        }
        fn footprint(&self) -> Footprint {
            Footprint::default()
        }
        fn stands_on(&self, _: TerrainMaterial, _: i32, _: i32) -> bool {
            true
        }
        fn grows(&self) -> bool {
            false
        }
    }
    let columns = field(8, |_, _| Grass);
    let rules = WfcRules::new(0.1, [("visitor", 50.0)]);
    let grown = solve_chunk(WfcInput {
        columns: &columns,
        blueprints: &[Visitor],
        rules: &rules,
        seed: 1,
        config: WfcConfig::DEFAULT,
    });
    assert!(grown.is_empty());
}

#[test]
fn multipliers_move_a_kind_from_place_to_place() {
    let (columns, kinds) = (field(20, |_, _| Grass), kinds());
    let rules = WfcRules::new(4.0, [("bush", 1.0)]);
    let input = input(&columns, &kinds, &rules, 4);
    let village = |cell: usize, _| if columns[cell].coord.x < 6 { 3.0 } else { 0.0 };
    let grown = run(WfcSolve::new(input).with_multipliers(village), input);
    assert!(!grown.is_empty());
    assert!(grown.iter().all(|one| one.anchor.x < 6));
}

#[test]
fn caps_hold_for_a_kind_and_for_a_family() {
    let (columns, kinds) = (field(24, |_, _| Grass), kinds());
    let mut rules = WfcRules::new(0.5, [("house", 50.0), ("bush", 1.0), ("rock", 1.0)]);
    rules.families.insert(
        "green".to_owned(),
        vec!["bush".to_owned(), "rock".to_owned()],
    );
    rules.max_per_chunk.insert("house".to_owned(), 3.0);
    rules.max_per_chunk.insert("green".to_owned(), 5.0);
    let grown = solve_chunk(input(&columns, &kinds, &rules, 5));
    let count = |wanted: &[usize]| {
        let of_these = grown.iter().filter(|one| wanted.contains(&one.blueprint));
        of_these.count()
    };
    assert_eq!((count(&[0]), count(&[1, 2])), (3, 5));
}

#[test]
fn nothing_grows_when_nothing_weighs_most() {
    let (columns, kinds) = (field(16, |_, _| Grass), kinds());
    let rules = WfcRules::new(1e12, [("house", 1.0)]);
    assert!(solve_chunk(input(&columns, &kinds, &rules, 3)).is_empty());
    assert!(solve_chunk(input(&columns, &[], &rules, 3)).is_empty());
    assert!(solve_chunk(input(&[], &kinds, &rules, 3)).is_empty());
}

#[test]
fn clumps_gather_what_grows() {
    let (columns, kinds) = (field(32, |_, _| Grass), kinds());
    let mut rules = WfcRules::new(4.0, [("bush", 1.0)]);
    let even = solve_chunk(input(&columns, &kinds, &rules, 2));
    let clump = ClusterRule {
        members: vec!["bush".to_owned()],
        scale: 9.0,
        threshold: 0.7,
        inside: 20.0,
        outside: 0.01,
    };
    rules.clusters.insert("bushes".to_owned(), clump);
    let clumped = solve_chunk(input(&columns, &kinds, &rules, 2));
    let empty_blocks = |grown: &[Grown]| {
        let blocks: HashSet<(i32, i32)> = grown
            .iter()
            .map(|one| (one.anchor.x / 4, one.anchor.y / 4))
            .collect();
        64 - blocks.len()
    };
    assert!(empty_blocks(&clumped) > empty_blocks(&even));
}

#[test]
fn a_solve_in_steps_ends_the_same_as_at_once() {
    let (columns, kinds, rules) = (field(16, |_, _| Grass), kinds(), busy());
    let whole = input(&columns, &kinds, &rules, 8);
    let slow = WfcInput {
        config: WfcConfig {
            cells_per_step: 1,
            ..WfcConfig::DEFAULT
        },
        ..whole
    };
    let mut solve = WfcSolve::new(slow);
    let mut steps = 0;
    while !solve.advance(slow) {
        steps += 1;
    }
    assert!(steps > 50 && solve.is_done() && solve.advance(slow));
    assert_eq!(solve.finish(), solve_chunk(whole));
}
