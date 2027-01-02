use std::sync::Arc;

use super::super::config::tests::{fixture, with, world_of, world_with};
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

/// Whether any column of the lot's plot has a column of `street` beside it.
fn plot_touches(lot: &Lot, is_street: impl Fn(i32, i32) -> bool) -> bool {
    (0..lot.span).any(|dy| {
        (0..lot.span).any(|dx| {
            [(1, 0), (-1, 0), (0, 1), (0, -1)]
                .into_iter()
                .any(|(ox, oy)| is_street(lot.anchor.x + dx + ox, lot.anchor.y + dy + oy))
        })
    })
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

#[test]
fn every_site_lays_a_settlement_that_stays_inside_its_own_cell() {
    let config = fixture();
    let world = world_of(config.clone());
    let margin = config.layout.margin();
    for site_y in -2..2 {
        for site_x in -2..2 {
            let settlement = settlement_in(&world, site_x, site_y).expect("chance is one");
            let grid = settlement.bounds();
            assert!(grid.min_x - margin >= site_x * config.spacing);
            assert!(grid.min_y - margin >= site_y * config.spacing);
            assert!(grid.max_x + margin < (site_x + 1) * config.spacing);
            assert!(grid.max_y + margin < (site_y + 1) * config.spacing);
        }
    }
}

#[test]
fn the_grid_has_as_many_blocks_as_the_layout_allows() {
    let config = with(|config| {
        config.layout.blocks = (2, 4);
    });
    let world = world_of(config.clone());
    for site in 0..8 {
        let settlement = settlement_in(&world, site, 0).expect("chance is one");
        assert!((2..=4).contains(&settlement.cols()));
        assert!((2..=4).contains(&settlement.rows()));
        let grid = settlement.bounds();
        assert_eq!(grid.max_x - grid.min_x + 1, settlement.cols() * 6 + 1);
        assert_eq!(grid.max_y - grid.min_y + 1, settlement.rows() * 6 + 1);
    }
}

#[test]
fn the_middle_block_is_the_centre_and_the_rest_are_homes_or_parks() {
    let world = world_of(fixture());
    let settlement = some_settlement(&world);
    let (homes, park) = (
        zone(&world, ZoneRole::Residential),
        zone(&world, ZoneRole::Park),
    );
    for j in 0..3 {
        for i in 0..3 {
            let dealt = settlement.block_zone(i, j).expect("nothing is trimmed");
            if (i, j) == (1, 1) {
                assert_eq!(dealt, zone(&world, ZoneRole::Center));
            } else {
                assert!(dealt == homes || dealt == park);
            }
        }
    }
}

#[test]
fn the_blocks_facing_the_camera_turn_into_parks() {
    let config = with(|config| {
        config.layout.front_park = 1.0;
    });
    let world = world_of(config.clone());
    let park = zone(&world, ZoneRole::Park);
    for site in 0..6 {
        let settlement = settlement_in(&world, site, 1).expect("chance is one");
        for k in 0..3 {
            assert_eq!(settlement.block_zone(k, 0), Some(park));
            assert_eq!(settlement.block_zone(0, k), Some(park));
        }
    }
}

#[test]
fn a_trimmed_corner_turns_into_edge_and_takes_its_outer_streets_along() {
    let config = with(|config| {
        config.layout.trim = 1.0;
    });
    let world = world_of(config.clone());
    let edge = zone(&world, ZoneRole::Edge);
    let settlement = some_settlement(&world);
    let grid = settlement.bounds();
    for (i, j) in [(0, 0), (2, 0), (0, 2), (2, 2)] {
        assert_eq!(settlement.block_zone(i, j), None);
        for cell in block_cells(&settlement, i, j) {
            assert_eq!(world.zone_at(cell.x, cell.y), Some(edge));
        }
    }
    for (x, y) in [
        (grid.min_x, grid.min_y),
        (grid.max_x, grid.min_y),
        (grid.min_x, grid.max_y),
        (grid.max_x, grid.max_y),
    ] {
        assert_eq!(world.zone_at(x, y), Some(edge));
    }
    assert!(settlement.block_zone(1, 0).is_some());
    assert!(settlement.block_zone(1, 1).is_some());
}

#[test]
fn every_lot_outside_a_park_stands_on_the_rim_beside_a_street_and_no_two_touch() {
    let world = world_of(fixture());
    let street = zone(&world, ZoneRole::Street);
    let park = zone(&world, ZoneRole::Park);
    let mut seen = 0;
    for site in 0..8 {
        let settlement = settlement_in(&world, site, 3).expect("chance is one");
        let lots = settlement.lots();
        for lot in lots {
            seen += 1;
            let beside_street = plot_touches(lot, |x, y| lane(&world, x, y) == Some(street));
            assert!(beside_street || lot.zone == park, "{lot:?}");
            assert_eq!(world.zone_at(lot.anchor.x, lot.anchor.y), Some(lot.zone));
            for other in lots {
                let apart =
                    (lot.anchor.x - other.anchor.x).abs() + (lot.anchor.y - other.anchor.y).abs();
                assert_ne!(apart, 1, "{lot:?} touches {other:?}");
            }
        }
    }
    assert!(seen > 30, "the fixture raised only {seen} lots");
}

#[test]
fn every_block_but_a_park_raises_as_many_lots_as_the_layout_allows() {
    let config = fixture();
    let world = world_of(config.clone());
    let layout = config.layout;
    let park = zone(&world, ZoneRole::Park);
    for site in 0..6 {
        let settlement = settlement_in(&world, site, 4).expect("chance is one");
        for j in 0..settlement.rows() {
            for i in 0..settlement.cols() {
                if settlement.block_zone(i, j) == Some(park) {
                    continue;
                }
                let rect = settlement.block_rect(i, j);
                let corner = WorldCoord {
                    x: rect.min_x,
                    y: rect.min_y,
                };
                let count = settlement
                    .lots()
                    .iter()
                    .filter(|lot| lot.block == corner)
                    .count() as u32;
                assert!(
                    (layout.lots.0..=layout.lots.1).contains(&count),
                    "block ({i}, {j}) raised {count} lots"
                );
            }
        }
        for lot in settlement.lots() {
            assert!((lot.block.x..lot.block.x + layout.block).contains(&lot.anchor.x));
            assert!((lot.block.y..lot.block.y + layout.block).contains(&lot.anchor.y));
        }
    }
}

#[test]
fn whatever_their_shape_every_block_raises_lots_beside_a_street_and_none_touch() {
    let world = shaped((0.3, 0.2, 0.3));
    let street = zone(&world, ZoneRole::Street);
    let park = zone(&world, ZoneRole::Park);
    for site in 0..8 {
        let settlement = settlement_in(&world, site, 6).expect("chance is one");
        let lots = settlement.lots();
        for lot in lots {
            assert_eq!(world.zone_at(lot.anchor.x, lot.anchor.y), Some(lot.zone));
            let beside_street = plot_touches(lot, |x, y| lane(&world, x, y) == Some(street));
            assert!(beside_street || lot.zone == park, "{lot:?}");
            for other in lots {
                let apart =
                    (lot.anchor.x - other.anchor.x).abs() + (lot.anchor.y - other.anchor.y).abs();
                assert_ne!(apart, 1, "{lot:?} touches {other:?}");
            }
        }
        for j in 0..settlement.rows() {
            for i in 0..settlement.cols() {
                let rect = settlement.block_rect(i, j);
                let corner = WorldCoord {
                    x: rect.min_x,
                    y: rect.min_y,
                };
                assert!(
                    lots.iter().any(|lot| lot.block == corner),
                    "block ({i}, {j}) raised nothing"
                );
            }
        }
    }
}

#[test]
fn a_park_raises_a_lot_on_every_cell_of_one_checkerboard_colour_not_only_its_rim() {
    let world = world_with(|config| {
        config.zones.push(Zone::new(ZoneRole::Verge));
        config.layout.front_park = 1.0;
    });
    let park = zone(&world, ZoneRole::Park);
    let mut parks = 0;
    for site in 0..6 {
        let settlement = settlement_in(&world, site, 9).expect("chance is one");
        for j in 0..settlement.rows() {
            for i in 0..settlement.cols() {
                if settlement.block_zone(i, j) != Some(park) {
                    continue;
                }
                parks += 1;
                let rect = settlement.block_rect(i, j);
                let corner = WorldCoord {
                    x: rect.min_x,
                    y: rect.min_y,
                };
                let lots: Vec<WorldCoord> = settlement
                    .lots()
                    .iter()
                    .filter(|lot| lot.block == corner)
                    .map(|lot| lot.anchor)
                    .collect();
                for cell in block_cells(&settlement, i, j) {
                    let wanted = (cell.x + cell.y).rem_euclid(2) == 0
                        && world.zone_at(cell.x, cell.y) == Some(park);
                    assert_eq!(lots.contains(&cell), wanted, "{cell:?}");
                }
            }
        }
    }
    assert!(parks > 10);
}

#[test]
fn inner_lots_fill_a_residential_block_behind_its_street_row_and_none_touch() {
    let rim_only = world_of(with(|config| {
        config.layout.lots = (3, 3);
        config.zones.push(Zone::new(ZoneRole::Verge));
    }));
    let inner = world_of(with(|config| {
        config.layout.lots = (4, 4);
        config.zones.push(Zone::new(ZoneRole::Verge));
        config.layout.inner_lots = true;
    }));
    let street = zone(&inner, ZoneRole::Street);
    let homes = zone(&inner, ZoneRole::Residential);
    let park = zone(&inner, ZoneRole::Park);
    let count = |world: &WorldSettlements| {
        (0..8)
            .map(|site| {
                settlement_in(world, site, 3)
                    .expect("chance is one")
                    .lots()
                    .iter()
                    .filter(|lot| lot.zone == homes)
                    .count()
            })
            .sum::<usize>()
    };
    let mut behind = 0;
    for site in 0..8 {
        let settlement = settlement_in(&inner, site, 3).expect("chance is one");
        let lots = settlement.lots();
        for lot in lots {
            assert_eq!(inner.zone_at(lot.anchor.x, lot.anchor.y), Some(lot.zone));
            let beside_street = plot_touches(lot, |x, y| inner.zone_at(x, y) == Some(street));
            if !beside_street {
                assert!(
                    lot.zone == homes || lot.zone == park,
                    "only a residential block (or a park) fills inward: {lot:?}"
                );
                behind += usize::from(lot.zone == homes);
            }
            for other in lots {
                let apart =
                    (lot.anchor.x - other.anchor.x).abs() + (lot.anchor.y - other.anchor.y).abs();
                assert_ne!(apart, 1, "{lot:?} touches {other:?}");
            }
        }
    }
    assert!(behind > 10, "only {behind} inner lots");
    assert!(count(&inner) > count(&rim_only));
}

/// Hills in the west and sea in the east.
fn coast(at: WorldCoord) -> Option<i32> {
    (at.x < 100).then(|| at.x.div_euclid(9))
}

#[test]
fn blocks_and_settlements_without_land_are_lost_and_the_rest_stay() {
    let (free, land) = (world_of(fixture()), world_of(fixture()).on_land(coast));
    let (mut lost, mut kept, mut broken) = (0, 0, 0);
    for site in -3..4 {
        let whole = free
            .settlement_of_site(site, 0)
            .expect("every site has one");
        let Some(left) = land.settlement_of_site(site, 0) else {
            lost += 1;
            assert!(whole.center.x > 90);
            continue;
        };
        kept += 1;
        assert_eq!(left.bounds(), whole.bounds());
        for (i, j) in (0..3).flat_map(|i| (0..3).map(move |j| (i, j))) {
            let is_dry = whole.block_rect(i, j).max_x < 100;
            broken += usize::from(!is_dry);
            assert_eq!(left.block_zone(i, j).is_some(), is_dry);
        }
    }
    assert!(
        lost > 0 && kept > 0,
        "{lost} lost and {kept} kept, {broken} blocks at sea"
    );
}

#[test]
fn each_must_has_a_level_lot_near_the_middle() {
    let config = || {
        let mut config = fixture();
        config.layout.lots = (2, 3);
        config.layout.blocks = (4, 4);
        config.musts = vec![7, 3];
        config
    };
    let world = world_of(config()).on_land(|at| Some(at.x.div_euclid(9)));
    let homes = zone(&world, ZoneRole::Residential);
    let mut served = 0;
    for site in 0..6 {
        let settlement = world
            .settlement_of_site(site, 0)
            .expect("every site has one");
        if !settlement.has_musts(&[7, 3]) {
            continue;
        }
        served += 1;
        let of = |must| {
            let mut lots = settlement
                .lots()
                .iter()
                .filter(|lot| lot.must == Some(must));
            let lot = *lots.next().expect("it has one");
            assert!(lots.next().is_none(), "and only one");
            let heights: Vec<_> = lot.cells().map(|cell| cell.x.div_euclid(9)).collect();
            assert!(heights.iter().all(|height| *height == heights[0]));
            assert_eq!(lot.zone, homes);
            let (dx, dy) = (
                lot.anchor.x - settlement.center.x,
                lot.anchor.y - settlement.center.y,
            );
            dx * dx + dy * dy
        };
        assert!(of(7) <= of(3), "the first one chooses first");
    }
    assert!(served > 0);
    assert!(!some_settlement(&world_of(fixture())).has_musts(&[7]));
}

#[test]
fn a_lot_can_be_of_another_size_and_a_block_can_have_none() {
    let large = world_with(|config| (config.layout.lot, config.layout.lots) = (3, (1, 1)));
    let homes = zone(&large, ZoneRole::Residential);
    let lots = large.settlement_of_site(0, 0).expect("it is there");
    let mut lots = lots.lots().iter().filter(|lot| lot.zone == homes);
    assert!(lots.all(|lot| lot.span == 3));
    let none = world_with(|config| config.layout.lots = (0, 0));
    assert!(some_settlement(&none).lots().is_empty());
}

#[test]
fn with_no_share_every_block_goes_to_the_first_zone() {
    let world = world_with(|config| {
        for zone in &mut config.zones {
            zone.share = 0.0;
        }
    });
    let homes = zone(&world, ZoneRole::Residential);
    let settlement = some_settlement(&world);
    assert_eq!(settlement.block_zone(0, 0), Some(homes));
    assert_eq!(settlement.block_zone(2, 1), Some(homes));
}
