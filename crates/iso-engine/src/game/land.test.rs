use iso_engine_core::terrain::BasicMaterial;
use serde_json::json;

use super::super::scenery::tests::{Meadow, at, bench, post};
use super::*;

const HOME: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };

fn land() -> Land<Meadow> {
    let mut land = Land::new(Meadow, LandConfig::DEFAULT);
    land.make_around(at(0, 0));
    land
}

/// Goes to `cell` and stays there until the world has caught up.
fn stay(land: &mut Land<Meadow>, cell: WorldCoord) {
    for _ in 0..200 {
        land.follow(cell);
    }
    land.make_around(cell);
}

#[test]
fn what_is_around_is_there_at_once() {
    let land = land();
    assert!(land.is_made_around(at(0, 0)));
    assert!(!land.is_made_around(at(2000, 0)));
    let around = chunks_around(HOME, land.chunks().radii().load);
    assert!(
        around
            .iter()
            .all(|&chunk| land.chunks().entities(chunk).is_some())
    );
    assert_eq!(
        land.column_at(at(0, 7)).map(|column| column.elevation),
        Some(-1)
    );
    assert_eq!(land.entity_at(at(4, 0)), Some(&post(4, 0)));
    assert!(land.is_made(at(0, 0)) && !land.is_made(at(9000, 0)));
}

#[test]
fn the_entities_around_a_place_are_those_of_its_chunks() {
    let land = land();
    let of_home = land.chunks().entities(HOME).unwrap();
    assert!(land.entities_around(at(4, 4), 0).eq(of_home));
    let more = land.entities_around(at(0, 0), 20).count();
    assert!(more > of_home.len());
    assert_eq!(land.entities_around(at(9000, 0), 5).count(), 0);
}

#[test]
fn there_is_room_where_the_ground_is_dry_level_and_free() {
    let mut land = land();
    let two = |x, y| [at(x, y), at(x + 1, y)];
    assert_eq!(land.room_for(&two(1, 1)), Some(0));
    assert_eq!(land.room_for(&two(3, 0)), None, "there is a post");
    assert_eq!(land.room_for(&two(1, 7)), None, "there is water");
    assert_eq!(land.room_for(&two(9000, 0)), None, "there is no world");
    assert!(land.put(bench(0, 1)));
    assert_eq!(land.room_for(&two(2, 1)), None, "the end of a bench");
}

#[test]
fn a_long_entity_is_found_on_each_of_its_cells() {
    let mut land = land();
    // Its anchor is in another chunk.
    assert!(land.put(bench(-1, 3)));
    for x in -1..=1 {
        assert_eq!(land.entity_at(at(x, 3)), Some(&bench(-1, 3)));
    }
    assert_eq!(land.entity_at(at(2, 3)), None);
    assert_eq!(land.obstacles_at(0, 3), vec![Obstacle::WALL]);
    assert_eq!(land.obstacles_at(1, 3), Vec::new());
    assert_eq!(land.take(at(1, 3)), Some(bench(-1, 3)));
    assert_eq!(land.take(at(1, 3)), None);
}

#[test]
fn nothing_is_put_where_there_is_no_world() {
    let mut land = land();
    assert!(!land.put(post(9000, 0)));
    assert!(land.edit(at(9000, 0), 1, BasicMaterial::Bare).is_err());
    assert_eq!(land.changes(), Vec::new());
}

#[test]
fn each_change_says_whose_shadows_to_make_again() {
    let config = LandConfig {
        shadow_reach: 2,
        ..LandConfig::DEFAULT
    };
    let mut land = Land::new(Meadow, config);
    land.make_around(at(0, 0));
    assert!(land.put(post(1, 1)));
    land.take(at(4, 0));
    land.edit(at(2, 2), 1, BasicMaterial::Bare)
        .expect("it is there");
    let centres = [at(1, 1), at(4, 0), at(2, 2)];
    assert_eq!(land.changes(), centres.map(|cell| around(cell, 2)));
    assert_eq!(land.changes(), Vec::new());
}

#[test]
fn what_was_left_behind_is_as_it_was() {
    let mut land = land();
    land.take(at(4, 0));
    land.put(bench(2, 2));
    land.edit(at(1, 1), 3, BasicMaterial::Bare)
        .expect("it is there");
    stay(&mut land, at(2000, 0));
    assert_eq!(land.column_at(at(1, 1)), None, "it is no longer in memory");
    stay(&mut land, at(0, 0));
    assert_eq!(
        land.column_at(at(1, 1)).map(|column| column.elevation),
        Some(3)
    );
    assert_eq!(land.entity_at(at(4, 0)), None);
    assert_eq!(land.entity_at(at(3, 2)), Some(&bench(2, 2)));
}

#[test]
fn a_save_keeps_what_is_near_and_what_is_far() {
    let mut played = land();
    played.take(at(4, 0));
    stay(&mut played, at(2000, 0));
    played.put(bench(2001, 2));
    let save = played.save(json!({ "x": 2000 }), json!("rules"));
    assert_eq!(save.chunks.len(), 2, "the rest can be made again");
    assert_eq!(
        (&save.player["x"], &save.systems),
        (&json!(2000), &json!("rules"))
    );

    let mut again = Land::new(Meadow, LandConfig::DEFAULT);
    again.load(&save);
    again.make_around(at(2000, 0));
    assert_eq!(again.entity_at(at(2003, 2)), Some(&bench(2001, 2)));
    stay(&mut again, at(0, 0));
    assert_eq!(again.entity_at(at(4, 0)), None);
}

#[test]
fn loading_changes_what_is_already_in_memory() {
    let mut land = land();
    let save = land.save(Value::Null, Value::Null);
    land.take(at(4, 0));
    assert!(save.chunks.is_empty(), "nothing had changed");
    let without = land.save(Value::Null, Value::Null);
    land.load(&save);
    land.make_around(at(0, 0));
    assert_eq!(land.entity_at(at(4, 0)), Some(&post(4, 0)));

    land.changes();
    let report = land.load(&without);
    assert!(report.damaged_chunks.is_empty());
    assert_eq!(land.entity_at(at(4, 0)), None);
    let home = land.chunks().grid().rect(HOME);
    assert!(land.changes().contains(&home), "its shadows are old");
}

#[test]
fn water_knows_how_far_its_shore_is() {
    let mut land = land();
    assert_eq!(land.water_at(at(3, 7)), None, "nobody measured it");
    land.measure_shores(&[HOME]);
    assert_eq!(land.water_at(at(3, 3)), None, "it is dry");
    let middle = |land: &Land<Meadow>, y| {
        let water = land.water_at(at(3, y)).expect("there is water");
        assert_eq!((water.level, water.elevation), (-1.0, -1.0));
        water.shore.iter().sum::<f32>() / 4.0
    };
    let (near, far) = (middle(&land, 6), middle(&land, 9));
    assert!(near < far, "{near} {far}");

    // An islet comes up next to it.
    land.edit(at(4, 9), 0, BasicMaterial::Shore)
        .expect("it is there");
    land.measure_shores(&[HOME]);
    assert!(middle(&land, 9) < far);
}

#[test]
fn the_nearest_of_something_is_found_within_reach() {
    let land = land();
    let from = |x, y| GridPoint { x, y };
    let water = |here, reach| land.nearest(here, reach, is_liquid);
    assert_eq!(water(from(0.0, 2.0), 12.0), Some(4.0));
    assert_eq!(water(from(0.3, 2.4), 12.0), Some(0.3_f64.hypot(3.6)));
    assert_eq!(water(from(0.0, 2.0), 3.9), None);
    assert_eq!(water(from(0.0, 8.0), 12.0), Some(0.0));
}

#[test]
fn a_ring_has_each_of_its_cells_once() {
    for (ring, count) in [(0, 1), (1, 8), (3, 24)] {
        let cells: std::collections::HashSet<_> = ring_around(at(5, 5), ring).collect();
        assert_eq!(cells.len(), count);
        assert_eq!(ring_around(at(5, 5), ring).count(), count);
        let far = |cell: &WorldCoord| (cell.x - 5).abs().max((cell.y - 5).abs());
        assert!(cells.iter().all(|cell| far(cell) == ring));
    }
}

#[test]
fn a_chunk_is_by_water_when_it_or_its_neighbour_has_some() {
    let mut land = land();
    let dry = ChunkCoord { cx: 0, cy: -1 };
    land.measure_shores(&[dry]);
    assert!(!land.is_by_water(dry));
    land.measure_shores(&[HOME]);
    assert!(land.is_by_water(dry) && land.is_by_water(HOME));
}

#[test]
fn a_shore_is_measured_once() {
    let mut land = land();
    land.measure_shores(&[HOME]);
    let was = std::ptr::from_ref(&land.shores[&HOME]);
    land.take(at(4, 0));
    land.measure_shores(&[HOME]);
    assert_eq!(std::ptr::from_ref(&land.shores[&HOME]), was);
    land.edit(at(0, 0), 1, BasicMaterial::Cover)
        .expect("it is there");
    assert!(!land.shores.contains_key(&HOME));
}

#[test]
fn shadows_see_what_stands_where_it_stands() {
    let mut land = land();
    land.edit(at(4, 0), 2, BasicMaterial::Cover)
        .expect("it is there");
    let standing: Vec<_> = land.standing(HOME).collect();
    assert_eq!(standing.len(), 1);
    assert_eq!(
        (standing[0].source, standing[0].elevation),
        ("/post.png", 2.0)
    );
    assert_eq!(land.columns(HOME).map(<[_]>::len), Some(32 * 32));
    let nowhere = ChunkCoord { cx: 300, cy: 0 };
    assert!(land.columns(nowhere).is_none());
    assert_eq!(land.standing(nowhere).count(), 0);
    assert_eq!(
        ShadowWorld::column_at(&land, at(0, 0)),
        Ground::column_at(&land, 0, 0)
    );
}

#[test]
fn what_is_being_placed_can_be_waited_for() {
    let mut land = Land::new(Meadow, LandConfig::DEFAULT);
    land.follow(at(0, 0));
    land.settle();
    let filled = |chunk: &ChunkCoord| land.chunks().entities(*chunk).is_some();
    let made = land.chunks().terrain().discovered_chunks();
    assert!(!made.is_empty() && made.iter().all(filled));
}

#[test]
fn a_chunk_is_put_back_whole_and_kept() {
    let mut land = land();
    let before = PlacedChunk {
        columns: land.columns(HOME).expect("it is made").to_vec(),
        entities: land.chunks().entities(HOME).expect("it is made").to_vec(),
    };
    land.edit(at(1, 1), 3, BasicMaterial::Bare)
        .expect("it is there");
    land.take(at(4, 0));
    let _ = land.changes();
    assert!(land.put_back(HOME, before.clone()));
    assert_eq!(land.columns(HOME), Some(before.columns.as_slice()));
    assert_eq!(land.entity_at(at(4, 0)), Some(&post(4, 0)));
    let (min_x, max_x) = (-8, 31 + 8);
    let changed = land.changes();
    assert!(
        changed
            .iter()
            .any(|it| (it.min_x, it.max_x) == (min_x, max_x))
    );
    assert_eq!(land.save(json!(null), json!(null)).chunks.len(), 1);
    assert!(!land.put_back(ChunkCoord { cx: 300, cy: 0 }, before));
}

#[test]
fn a_land_remembers_how_it_was_dressed() {
    let mut land = land();
    assert!(land.dressing().is_empty());
    land.dressing_mut().set_tint(at(1, 1), Some(3));
    assert_eq!(land.dressing().tint(at(1, 1)), Some(3));
}
