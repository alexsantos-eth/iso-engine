use std::sync::Arc;

use super::super::config::tests::{fixture, world_of, world_with};
use super::super::*;
use super::*;

/// The settlement of a site, where there always is one.
fn settlement_in(world: &WorldSettlements, site_x: i32, site_y: i32) -> Option<Arc<Settlement>> {
    world.settlement_of_site(site_x, site_y)
}

/// The zone of a column with every lane between blocks read as street, paved or not.
fn lane(world: &WorldSettlements, x: i32, y: i32) -> Option<usize> {
    world.settlement_at(x, y).and_then(|s| s.lane_at(x, y))
}

fn some_settlement(world: &WorldSettlements) -> Arc<Settlement> {
    settlement_in(world, 0, 0).expect("every site hosts a settlement in the fixture")
}

fn zone(world: &WorldSettlements, role: ZoneRole) -> usize {
    world.config().zone_of(role).expect("every role has a zone")
}

/// Every column of block `(i, j)`.
fn block_cells(settlement: &Settlement, i: i32, j: i32) -> Vec<WorldCoord> {
    let rect = settlement.block_rect(i, j);
    (rect.min_y..=rect.max_y)
        .flat_map(|y| (rect.min_x..=rect.max_x).map(move |x| WorldCoord { x, y }))
        .collect()
}

fn shaped((notch, shrink, merge): (f64, f64, f64)) -> WorldSettlements {
    world_with(|config| {
        config.layout.shapes = ShapeShares {
            notch,
            shrink,
            merge,
            split: 0.0,
        };
    })
}

/// The cells of block `(i, j)` the field hands to the street.
fn removed_cells(
    world: &WorldSettlements,
    settlement: &Settlement,
    i: i32,
    j: i32,
) -> Vec<WorldCoord> {
    let street = zone(world, ZoneRole::Street);
    block_cells(settlement, i, j)
        .into_iter()
        .filter(|cell| lane(world, cell.x, cell.y) == Some(street))
        .collect()
}

#[test]
fn only_the_middle_block_is_ringed_by_paved_street() {
    let world = shaped((0.0, 0.0, 0.0));
    let street = zone(&world, ZoneRole::Street);
    for site in 0..6 {
        let settlement = settlement_in(&world, site, 5).expect("chance is one");
        let ringed = |i: i32, j: i32| {
            let rect = settlement.block_rect(i, j);
            let paved = |x: i32, y: i32| world.zone_at(x, y) == Some(street);
            (rect.min_x - 1..=rect.max_x + 1)
                .all(|x| paved(x, rect.min_y - 1) && paved(x, rect.max_y + 1))
                && (rect.min_y - 1..=rect.max_y + 1)
                    .all(|y| paved(rect.min_x - 1, y) && paved(rect.max_x + 1, y))
        };
        for j in 0..settlement.rows() {
            for i in 0..settlement.cols() {
                let middle = (i, j) == (settlement.cols() / 2, settlement.rows() / 2);
                assert_eq!(ringed(i, j), middle, "block ({i}, {j}) of site {site}");
            }
        }
    }
}

#[test]
fn every_block_is_ringed_by_streets() {
    let world = world_of(fixture());
    let street = zone(&world, ZoneRole::Street);
    let settlement = some_settlement(&world);
    for j in 0..settlement.rows() {
        for i in 0..settlement.cols() {
            let rect = settlement.block_rect(i, j);
            for x in rect.min_x - 1..=rect.max_x + 1 {
                assert_eq!(lane(&world, x, rect.min_y - 1), Some(street));
                assert_eq!(lane(&world, x, rect.max_y + 1), Some(street));
            }
            for y in rect.min_y - 1..=rect.max_y + 1 {
                assert_eq!(lane(&world, rect.min_x - 1, y), Some(street));
                assert_eq!(lane(&world, rect.max_x + 1, y), Some(street));
            }
        }
    }
}

#[test]
fn every_column_of_a_block_belongs_to_the_zone_it_was_dealt() {
    let world = world_of(fixture());
    let settlement = some_settlement(&world);
    for j in 0..settlement.rows() {
        for i in 0..settlement.cols() {
            let dealt = settlement.block_zone(i, j).expect("nothing is trimmed");
            for cell in block_cells(&settlement, i, j) {
                assert_eq!(world.zone_at(cell.x, cell.y), Some(dealt), "{cell:?}");
            }
        }
    }
}

#[test]
fn every_side_opens_one_street_out_into_the_wild() {
    let config = fixture();
    let world = world_of(config.clone());
    let street = zone(&world, ZoneRole::Street);
    let reach = config.layout.exit;
    for site in 0..6 {
        let settlement = settlement_in(&world, site, 2).expect("chance is one");
        let grid = settlement.bounds();
        let column_exits = |x: i32| {
            (grid.min_y..=grid.max_y)
                .filter(|&y| world.zone_at(x, y) == Some(street))
                .count()
        };
        let row_exits = |y: i32| {
            (grid.min_x..=grid.max_x)
                .filter(|&x| world.zone_at(x, y) == Some(street))
                .count()
        };
        assert_eq!(column_exits(grid.min_x - reach), 1);
        assert_eq!(column_exits(grid.max_x + reach), 1);
        assert_eq!(row_exits(grid.min_y - reach), 1);
        assert_eq!(row_exits(grid.max_y + reach), 1);
        assert_eq!(column_exits(grid.min_x - reach - 1), 0);
    }
}

#[test]
fn the_open_band_around_the_streets_is_edge_and_beyond_it_is_wild() {
    let config = fixture();
    let world = world_of(config.clone());
    let edge = zone(&world, ZoneRole::Edge);
    let street = zone(&world, ZoneRole::Street);
    let settlement = some_settlement(&world);
    let grid = settlement.bounds();
    let band = config.layout.edge;
    for x in grid.min_x..=grid.max_x {
        for offset in 1..=band {
            let found = world.zone_at(x, grid.min_y - offset);
            assert!(found == Some(edge) || found == Some(street));
        }
        let beyond = world.zone_at(x, grid.min_y - band - 1);
        assert!(beyond.is_none() || beyond == Some(street));
    }
}

#[test]
fn with_a_verge_nothing_of_a_block_stands_right_in_front_of_a_street() {
    let world = world_with(|config| {
        config.zones.push(Zone::new(ZoneRole::Verge));
        config.layout.shapes.notch = 0.25;
        config.layout.shapes.shrink = 0.15;
        config.layout.shapes.merge = 0.2;
        config.layout.shapes.split = 0.15;
    });
    let street = zone(&world, ZoneRole::Street);
    let verge = world
        .config()
        .zone_of(ZoneRole::Verge)
        .expect("the fixture declares a verge");
    let roles = [ZoneRole::Center, ZoneRole::Residential, ZoneRole::Park];
    let mut verges = 0;
    for site in 0..6 {
        let settlement = settlement_in(&world, site, 7).expect("chance is one");
        let grid = settlement.bounds();
        for y in grid.min_y..=grid.max_y {
            for x in grid.min_x..=grid.max_x {
                let found = world.zone_at(x, y);
                let behind = world.zone_at(x + 1, y) == Some(street)
                    || world.zone_at(x, y + 1) == Some(street);
                if found == Some(verge) {
                    verges += 1;
                    assert!(behind, "({x}, {y}) is verge with no street behind it");
                }
                if let Some(zone) = found
                    && roles.contains(&world.config().zones[zone].role)
                {
                    assert!(!behind, "({x}, {y}) hides the street behind it");
                }
            }
        }
        for lot in settlement.lots() {
            assert_ne!(world.zone_at(lot.anchor.x, lot.anchor.y), Some(verge));
        }
        for j in 0..settlement.rows() {
            for i in 0..settlement.cols() {
                let rect = settlement.block_rect(i, j);
                let corner = WorldCoord {
                    x: rect.min_x,
                    y: rect.min_y,
                };
                assert!(
                    settlement.lots().iter().any(|lot| lot.block == corner),
                    "block ({i}, {j}) raised nothing"
                );
            }
        }
    }
    assert!(verges > 50);
}

#[test]
fn the_main_road_takes_one_verge_column_and_only_the_main_road_does() {
    let world = world_of(fixture());
    let settlement = some_settlement(&world);
    let bounds = settlement.bounds();
    let mut widened = 0;
    for x in bounds.min_x - 8..=bounds.max_x + 8 {
        for y in bounds.min_y - 8..=bounds.max_y + 8 {
            if settlement.is_widening(x, y) {
                widened += 1;
                assert!(settlement.on_main_road(x, y + 1), "beside the main road");
                assert_ne!(settlement.base_zone_at(x, y), Some(settlement.street));
            }
        }
    }
    assert!(widened > 0, "the main road is widened somewhere");
}

#[test]
fn a_notched_block_hands_one_corner_square_of_half_its_side_to_the_street() {
    let world = shaped((1.0, 0.0, 0.0));
    let half = world.config().layout.block / 2;
    let mut notched = 0;
    for site in 0..6 {
        let settlement = settlement_in(&world, site, 5).expect("chance is one");
        for j in 0..settlement.rows() {
            for i in 0..settlement.cols() {
                let removed = removed_cells(&world, &settlement, i, j);
                if (i, j) == (settlement.cols() / 2, settlement.rows() / 2) {
                    assert_eq!(settlement.block_shape(i, j), BlockShape::Square);
                    assert!(removed.is_empty());
                    continue;
                }
                let BlockShape::Notched { high_x, high_y } = settlement.block_shape(i, j) else {
                    panic!("block ({i}, {j}) is {:?}", settlement.block_shape(i, j));
                };
                notched += 1;
                assert_eq!(removed.len() as i32, half * half);
                let rect = settlement.block_rect(i, j);
                for cell in removed {
                    let near_x = if high_x {
                        rect.max_x - cell.x
                    } else {
                        cell.x - rect.min_x
                    };
                    let near_y = if high_y {
                        rect.max_y - cell.y
                    } else {
                        cell.y - rect.min_y
                    };
                    assert!(near_x < half && near_y < half, "{cell:?}");
                }
            }
        }
    }
    assert!(notched > 20);
}

#[test]
fn a_shrunk_block_hands_one_whole_side_row_to_the_street() {
    let world = shaped((0.0, 1.0, 0.0));
    let block = world.config().layout.block;
    for site in 0..6 {
        let settlement = settlement_in(&world, site, 5).expect("chance is one");
        for j in 0..settlement.rows() {
            for i in 0..settlement.cols() {
                if (i, j) == (settlement.cols() / 2, settlement.rows() / 2) {
                    continue;
                }
                let BlockShape::Shrunk { along_x, high } = settlement.block_shape(i, j) else {
                    panic!("block ({i}, {j}) is {:?}", settlement.block_shape(i, j));
                };
                let removed = removed_cells(&world, &settlement, i, j);
                assert_eq!(removed.len() as i32, block);
                let rect = settlement.block_rect(i, j);
                let edge = match (along_x, high) {
                    (true, false) => removed.iter().all(|cell| cell.x == rect.min_x),
                    (true, true) => removed.iter().all(|cell| cell.x == rect.max_x),
                    (false, false) => removed.iter().all(|cell| cell.y == rect.min_y),
                    (false, true) => removed.iter().all(|cell| cell.y == rect.max_y),
                };
                assert!(edge, "{removed:?}");
            }
        }
    }
}

#[test]
fn a_split_block_is_cut_by_an_alley_that_joins_the_streets_on_both_sides() {
    let world = world_with(|config| {
        config.layout.shapes.split = 1.0;
    });
    let street = zone(&world, ZoneRole::Street);
    let half = world.config().layout.block / 2;
    let mut splits = 0;
    for site in 0..6 {
        let settlement = settlement_in(&world, site, 8).expect("chance is one");
        for j in 0..settlement.rows() {
            for i in 0..settlement.cols() {
                if (i, j) == (settlement.cols() / 2, settlement.rows() / 2) {
                    continue;
                }
                let BlockShape::Split { along_x } = settlement.block_shape(i, j) else {
                    panic!("block ({i}, {j}) is {:?}", settlement.block_shape(i, j));
                };
                splits += 1;
                let rect = settlement.block_rect(i, j);
                let alley: Vec<WorldCoord> = if along_x {
                    (rect.min_y - 1..=rect.max_y + 1)
                        .map(|y| WorldCoord {
                            x: rect.min_x + half,
                            y,
                        })
                        .collect()
                } else {
                    (rect.min_x - 1..=rect.max_x + 1)
                        .map(|x| WorldCoord {
                            x,
                            y: rect.min_y + half,
                        })
                        .collect()
                };
                for cell in &alley {
                    assert_eq!(lane(&world, cell.x, cell.y), Some(street), "{cell:?}");
                }
                let carved = removed_cells(&world, &settlement, i, j);
                assert_eq!(carved.len() as i32, world.config().layout.block);
            }
        }
    }
    assert!(splits > 20);
}

#[test]
fn a_merged_block_swallows_the_street_to_its_neighbour_but_not_the_crossings() {
    let world = shaped((0.0, 0.0, 1.0));
    let street = zone(&world, ZoneRole::Street);
    let mut merges = 0;
    for site in 0..6 {
        let settlement = settlement_in(&world, site, 5).expect("chance is one");
        let mut partners = std::collections::HashSet::new();
        for j in 0..settlement.rows() {
            for i in 0..settlement.cols() {
                let rect = settlement.block_rect(i, j);
                let dealt = settlement.block_zone(i, j);
                let (segment, other): (Vec<WorldCoord>, (i32, i32)) =
                    match settlement.block_shape(i, j) {
                        BlockShape::MergedX => (
                            (rect.min_y..=rect.max_y)
                                .map(|y| WorldCoord {
                                    x: rect.max_x + 1,
                                    y,
                                })
                                .collect(),
                            (i + 1, j),
                        ),
                        BlockShape::MergedY => (
                            (rect.min_x..=rect.max_x)
                                .map(|x| WorldCoord {
                                    x,
                                    y: rect.max_y + 1,
                                })
                                .collect(),
                            (i, j + 1),
                        ),
                        _ => continue,
                    };
                merges += 1;
                assert!(partners.insert((i, j)), "({i}, {j}) merges twice");
                assert!(partners.insert(other), "{other:?} merges twice");
                assert_eq!(settlement.block_zone(other.0, other.1), dealt);
                assert_eq!(settlement.block_shape(other.0, other.1), BlockShape::Square);
                for cell in &segment {
                    assert_eq!(lane(&world, cell.x, cell.y), dealt, "{cell:?}");
                }
                let first = segment[0];
                let last = segment[segment.len() - 1];
                let (before, after) = if first.x == last.x {
                    (
                        WorldCoord {
                            x: first.x,
                            y: first.y - 1,
                        },
                        WorldCoord {
                            x: last.x,
                            y: last.y + 1,
                        },
                    )
                } else {
                    (
                        WorldCoord {
                            x: first.x - 1,
                            y: first.y,
                        },
                        WorldCoord {
                            x: last.x + 1,
                            y: last.y,
                        },
                    )
                };
                assert_eq!(lane(&world, before.x, before.y), Some(street));
                assert_eq!(lane(&world, after.x, after.y), Some(street));
            }
        }
    }
    assert!(merges > 5, "only {merges} merges");
}

#[test]
fn each_road_ends_beside_its_gate_and_the_settlement_is_where_the_gate_says() {
    let world = world_of(fixture());
    let settlement = some_settlement(&world);
    let street = zone(&world, ZoneRole::Street);
    for Gate { at, toward } in settlement.gates() {
        let beside = (at.x - toward.y.abs(), at.y - toward.x.abs());
        assert_eq!(settlement.zone_at(beside.0, beside.1), Some(street));
        let beyond = (beside.0 - toward.x, beside.1 - toward.y);
        assert_eq!(
            settlement.zone_at(beyond.0, beyond.1),
            None,
            "it is the last one"
        );
        let inward = settlement.zone_at(at.x + toward.x * 12, at.y + toward.y * 12);
        assert!(inward.is_some());
    }
}

#[test]
fn a_block_that_is_not_there_has_no_zone() {
    let settlement = some_settlement(&world_of(fixture()));
    assert_eq!(settlement.block_zone(-1, 0), None);
    assert_eq!(settlement.block_zone(0, settlement.rows()), None);
    assert_eq!(
        settlement.block_shape(settlement.cols(), 0),
        BlockShape::Square
    );
}
