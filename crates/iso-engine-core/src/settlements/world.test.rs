use std::sync::Arc;

use super::super::config::tests::{fixture, with, world_of, world_with};
use super::super::*;
use super::*;
use crate::terrain::BasicMaterial;

/// The settlement of a site, where there always is one.
fn settlement_in(world: &WorldSettlements, site_x: i32, site_y: i32) -> Option<Arc<Settlement>> {
    world.settlement_of_site(site_x, site_y)
}

fn some_settlement(world: &WorldSettlements) -> Arc<Settlement> {
    settlement_in(world, 0, 0).expect("every site hosts a settlement in the fixture")
}

fn zone(world: &WorldSettlements, role: ZoneRole) -> usize {
    world.config().zone_of(role).expect("every role has a zone")
}

#[test]
fn a_chance_below_one_leaves_sites_empty() {
    let config = with(|config| {
        config.chance = 0.3;
    });
    let world = world_of(config.clone());
    let hosted = (0..20)
        .filter(|&site| settlement_in(&world, site, 0).is_some())
        .count();
    assert!(hosted > 0 && hosted < 20, "{hosted}");
}

#[test]
fn resolving_a_whole_area_answers_exactly_what_the_columns_answer_one_by_one() {
    let world = world_of(fixture());
    let coords: Vec<WorldCoord> = (-70..70)
        .flat_map(|y| (-70..70).map(move |x| WorldCoord { x, y }))
        .step_by(3)
        .collect();
    let zones = world.zones_over(&coords);
    for (coord, zone) in coords.iter().zip(&zones) {
        assert_eq!(*zone, world.zone_at(coord.x, coord.y));
    }
    assert!(zones.iter().any(Option::is_some) && zones.iter().any(Option::is_none));
}

#[test]
fn the_zone_of_a_column_never_depends_on_which_column_was_asked_first() {
    let world = world_of(fixture());
    let forward: Vec<_> = (0..60).map(|x| world.zone_at(x, 20)).collect();
    let backward: Vec<_> = (0..60).rev().map(|x| world.zone_at(x, 20)).collect();
    assert!(forward.iter().eq(backward.iter().rev()));
}

#[test]
fn the_streets_of_an_area_are_exactly_its_street_zone_columns() {
    let world = world_of(fixture());
    let street = zone(&world, ZoneRole::Street);
    let coords: Vec<WorldCoord> = (-10..70)
        .flat_map(|y| (-10..70).map(move |x| WorldCoord { x, y }))
        .collect();
    let streets = world.streets_over(&coords);
    for (coord, &paved) in coords.iter().zip(&streets) {
        assert_eq!(paved, world.zone_at(coord.x, coord.y) == Some(street));
    }
    assert!(streets.iter().any(|&paved| paved));
}

#[test]
fn the_blocks_of_an_area_are_its_centre_residential_park_and_verge_columns() {
    let world = world_with(|config| {
        config.zones.push(Zone::new(ZoneRole::Verge));
    });
    let roles = [
        ZoneRole::Center,
        ZoneRole::Residential,
        ZoneRole::Park,
        ZoneRole::Verge,
    ];
    let coords: Vec<WorldCoord> = (-10..70)
        .flat_map(|y| (-10..70).map(move |x| WorldCoord { x, y }))
        .collect();
    let blocks = world.blocks_over(&coords);
    let verge = world.config().zone_of(ZoneRole::Verge);
    assert!(
        coords
            .iter()
            .any(|coord| world.zone_at(coord.x, coord.y) == verge)
    );
    for (coord, &block) in coords.iter().zip(&blocks) {
        let expected = world
            .zone_at(coord.x, coord.y)
            .is_some_and(|zone| roles.contains(&world.config().zones[zone].role));
        assert_eq!(block, expected);
    }
    assert!(blocks.iter().any(|&block| block));
}

#[test]
fn lots_in_an_area_are_the_lots_whose_anchor_falls_inside_it() {
    let world = world_of(fixture());
    let settlement = some_settlement(&world);
    let grid = settlement.bounds();
    let half = WorldRect {
        min_x: grid.min_x,
        min_y: grid.min_y,
        max_x: (grid.min_x + grid.max_x) / 2,
        max_y: grid.max_y,
    };
    let expected: Vec<Lot> = settlement
        .lots()
        .iter()
        .copied()
        .filter(|lot| {
            (half.min_x..=half.max_x).contains(&lot.anchor.x)
                && (half.min_y..=half.max_y).contains(&lot.anchor.y)
        })
        .collect();
    let mut found = world.lots_in(half);
    found.sort_by_key(|lot| (lot.anchor.y, lot.anchor.x));
    let mut expected = expected;
    expected.sort_by_key(|lot| (lot.anchor.y, lot.anchor.x));
    assert_eq!(found, expected);
    assert!(!world.lots_in(grid).is_empty());
}

#[test]
fn another_seed_moves_the_settlements() {
    let of = |seed| WorldSettlements::new(seed, fixture()).expect("the fixture is valid");
    let bounds = |world: &WorldSettlements| -> Vec<WorldRect> {
        (0..6)
            .filter_map(|site| Some(world.settlement_of_site(site, 0)?.bounds()))
            .collect()
    };
    assert_ne!(bounds(&of(1)), bounds(&of(2)));
    assert_eq!(bounds(&of(1)), bounds(&of(1)));
}

#[test]
fn a_settlement_is_only_found_on_its_own_columns() {
    let world = world_of(fixture());
    let settlement = some_settlement(&world);
    let center = settlement.center;
    assert_eq!(
        world.settlement_at(center.x, center.y),
        Some(settlement.clone())
    );
    let outside = settlement.bounds().min_x - world.config().layout.margin() - 1;
    assert_eq!(world.settlement_at(outside, center.y), None);
    assert_eq!(world.zone_at(outside, center.y), None);
}

#[test]
fn players_begin_on_a_road_near_the_origin_in_every_world() {
    for seed in 0..40 {
        let world = WorldSettlements::new(seed, fixture()).expect("the fixture is valid");
        let start = world.start().expect("every site has a settlement");
        let far = world.config().spacing * 2;
        assert!(start.x.abs().max(start.y.abs()) < far);
        let here = world.settlement_at(start.x, start.y).expect("it is in one");
        let inward = world.config().start_inward;
        let is_on_it = |gate: &Gate| {
            (
                gate.at.x + gate.toward.x * inward,
                gate.at.y + gate.toward.y * inward,
            ) == (start.x, start.y)
        };
        assert!(here.gates().iter().any(is_on_it));
    }
}

#[test]
fn where_players_begin_can_be_moved() {
    let usual = world_of(fixture()).start().expect("there is one");
    let inner = world_with(|config| config.start_inward = 0).start();
    let inner = inner.expect("there is one");
    assert_eq!((usual.x - inner.x).abs() + (usual.y - inner.y).abs(), 4);
    let sea = |_| None;
    assert_eq!(world_of(fixture()).on_land(sea).start(), None);
    let near = world_with(|config| (config.chance, config.start_rings) = (0.000_1, 0));
    assert_eq!(near.start(), None);
}

#[test]
fn a_settlement_is_worked_out_once_for_all_the_clones_of_a_world() {
    let world = world_of(fixture());
    let clone = world.clone();
    let first = world.settlement_of_site(3, 0).expect("it is there");
    let again = clone.settlement_of_site(3, 0).expect("it is there");
    assert!(Arc::ptr_eq(&first, &again));
    assert_eq!(world.found(3, 0).as_ref(), Some(&*first));
}

/// Flat land, all of it covered.
fn meadow(area: WorldRect) -> Vec<TerrainColumn> {
    let rows = (area.min_y..=area.max_y).flat_map(|y| {
        (area.min_x..=area.max_x).map(move |x| TerrainColumn {
            coord: WorldCoord { x, y },
            elevation: 1,
            surface: BasicMaterial::Cover,
            walkable: true,
        })
    });
    rows.collect()
}

#[test]
fn a_chunk_is_paved_with_its_streets_and_the_roads_between_settlements() {
    let area = |from: i32, to: i32| WorldRect {
        min_x: from,
        min_y: from,
        max_x: to,
        max_y: to,
    };
    let joined = world_of(fixture());
    let alone = world_with(|config| config.roads.joined = false);
    let paved = |world: &WorldSettlements| {
        let mut land = meadow(area(0, 119));
        let count = world.pave(RoadSurfaces::DEFAULT, &mut land);
        let roads = land.iter().filter(|one| one.surface == BasicMaterial::Road);
        assert_eq!(roads.count(), count);
        count
    };
    assert!(paved(&joined) > paved(&alone) && paved(&alone) > 0);
}

#[test]
fn the_game_says_where_a_road_cannot_go() {
    let world = world_of(fixture());
    let land = meadow(WorldRect {
        min_x: 0,
        min_y: 0,
        max_x: 119,
        max_y: 119,
    });
    let count = |can_cross: bool| {
        let paved = world.paving_over(&land, |_| can_cross);
        paved.into_iter().filter(|paved| *paved).count()
    };
    assert!(count(true) > count(false));
}

#[test]
fn a_world_says_what_it_is_made_of() {
    let world = world_of(fixture()).on_land(|_| Some(1));
    let text = format!("{world:?}");
    assert!(text.contains("has_land: true") && text.contains("spacing: 60"));
}
