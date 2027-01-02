use std::collections::HashSet;

use super::super::config::tests::world_with;
use super::*;

fn world(chance: f64) -> WorldSettlements {
    world_with(|config| config.chance = chance)
}

fn cells(x0: i32, y0: i32, size: i32) -> Vec<WorldCoord> {
    (y0..y0 + size)
        .flat_map(|y| (x0..x0 + size).map(move |x| WorldCoord { x, y }))
        .collect()
}

#[test]
fn a_chunk_paves_the_same_columns_whoever_asks() {
    let world = world(0.5);
    let whole = cells(-64, -64, 192);
    let paved: HashSet<_> = whole
        .iter()
        .zip(world.roads_over(&whole))
        .filter(|(_, on)| *on)
        .map(|(c, _)| *c)
        .collect();
    for (x0, y0) in [(-64, -64), (0, 32), (96, 64), (32, -32)] {
        let chunk = cells(x0, y0, 32);
        for (c, on) in chunk.iter().zip(world.roads_over(&chunk)) {
            assert_eq!(on, paved.contains(c), "{c:?}");
        }
    }
}

#[test]
fn the_roads_join_every_site_to_its_neighbours() {
    let world = world(1.0);
    let spacing = world.config().spacing;
    let area = cells(0, 0, spacing * 3);
    let on: HashSet<_> = area
        .iter()
        .zip(world.roads_over(&area))
        .filter(|(_, on)| *on)
        .map(|(c, _)| *c)
        .collect();
    let gates = |sx, sy| {
        world
            .settlement_of_site(sx, sy)
            .expect("every site hosts")
            .gates()
            .map(|gate| gate.at)
    };
    for (a, b) in [
        (gates(0, 1)[EAST], gates(1, 1)[WEST]),
        (gates(1, 0)[SOUTH], gates(1, 1)[NORTH]),
        (gates(1, 1)[EAST], gates(2, 1)[WEST]),
    ] {
        assert!(on.contains(&a) && on.contains(&b), "{a:?} {b:?}");
        let mut seen = HashSet::from([a]);
        let mut open = vec![a];
        while let Some(at) = open.pop() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let next = WorldCoord {
                    x: at.x + dx,
                    y: at.y + dy,
                };
                if on.contains(&next) && seen.insert(next) {
                    open.push(next);
                }
            }
        }
        assert!(seen.contains(&b), "{a:?} does not reach {b:?}");
    }
}

#[test]
fn empty_sites_still_carry_the_roads_through() {
    let world = world(0.001);
    let area = cells(0, 0, 140);
    let paved = world.roads_over(&area).into_iter().filter(|on| *on).count();
    assert!(paved > 100);
}

#[test]
fn settlements_can_be_left_without_roads_between_them() {
    let world = world_with(|config| config.roads.joined = false);
    let area = cells(0, 0, 120);
    assert!(!world.roads_over(&area).contains(&true));
    assert!(world.roads_over(&[]).is_empty());
}

#[test]
fn a_road_goes_straight_on_for_as_long_as_it_is_told() {
    let from = WorldCoord { x: 0, y: 0 };
    let to = WorldCoord { x: 20, y: 6 };
    for straight in [2, 8] {
        let [first, across, last] = route((from, to), true, straight, 0.0);
        assert_eq!((first.max_x, across.min_x), (straight, straight));
        assert_eq!((across.min_y, across.max_y), (0, 6));
        assert_eq!((last.min_x, last.max_x), (straight, 20));
    }
    let [near, ..] = route((from, WorldCoord { x: 3, y: 1 }), true, 2, 0.9);
    assert_eq!(near.max_x, 1, "without room it turns half way");
}

#[test]
fn a_crossing_keeps_away_from_the_edges_of_its_site() {
    let at = |inset| {
        let world = world_with(|config| (config.chance, config.roads.inset) = (0.000_1, inset));
        world.anchors_of(0, 0)[0]
    };
    for inset in [5, 25, 40] {
        let crossing = at(inset);
        assert!(crossing.x >= inset && crossing.y >= inset);
    }
}
