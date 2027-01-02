use iso_engine_core::grid::{ChunkCoord, ChunkGrid};
use iso_engine_core::terrain::{BasicMaterial, TerrainColumn};
use iso_engine_core::world::{PlacedAtOnce, WorldContent};

use super::*;
use crate::game::LandConfig;
use crate::game::scenery::tests::{Meadow, Thing, at, bench, post};

/// The meadow of the other tests, with names that say which way things face.
pub struct Workshop;

const IDS: [&str; 3] = ["/post.png", "/bench.png", "wall_x"];

impl WorldContent for Workshop {
    type Material = BasicMaterial;
    type Entity = Thing;
    type Task = PlacedAtOnce<Thing>;

    fn terrain(&self, grid: ChunkGrid, chunk: ChunkCoord) -> Vec<TerrainColumn> {
        Meadow.terrain(grid, chunk)
    }

    fn place(&self, chunk: ChunkCoord, columns: Vec<TerrainColumn>) -> Self::Task {
        Meadow.place(chunk, columns)
    }

    fn save_entity(&self, thing: &Thing) -> SavedEntity {
        Meadow.save_entity(thing)
    }

    fn restore_entity(&self, saved: &SavedEntity) -> Option<Thing> {
        Meadow.restore_entity(saved)
    }
}

impl Scenery for Workshop {
    fn source<'a>(&'a self, thing: &'a Thing) -> &'a str {
        Meadow.source(thing)
    }

    fn footprint(&self, thing: &Thing) -> iso_engine_core::footprint::Footprint {
        Meadow.footprint(thing)
    }
}

impl Blueprints for Workshop {
    fn blueprint_id(&self, index: usize) -> Option<&str> {
        IDS.get(index).copied()
    }
}

pub fn workshop() -> Land<Workshop> {
    let mut land = Land::new(Workshop, LandConfig::DEFAULT);
    land.make_around(at(0, 0));
    land
}

#[test]
fn only_a_name_with_its_twin_in_the_list_turns() {
    struct Pair;
    impl WorldContent for Pair {
        type Material = BasicMaterial;
        type Entity = Thing;
        type Task = PlacedAtOnce<Thing>;
        fn terrain(&self, grid: ChunkGrid, chunk: ChunkCoord) -> Vec<TerrainColumn> {
            Meadow.terrain(grid, chunk)
        }
        fn place(&self, chunk: ChunkCoord, columns: Vec<TerrainColumn>) -> Self::Task {
            Meadow.place(chunk, columns)
        }
        fn save_entity(&self, thing: &Thing) -> SavedEntity {
            Meadow.save_entity(thing)
        }
        fn restore_entity(&self, _: &SavedEntity) -> Option<Thing> {
            None
        }
    }
    impl Scenery for Pair {
        fn source<'a>(&'a self, _: &'a Thing) -> &'a str {
            "/post.png"
        }
    }
    impl Blueprints for Pair {
        fn blueprint_id(&self, index: usize) -> Option<&str> {
            ["box", "wall_x", "wall_y"].get(index).copied()
        }
    }
    let turned = [0, 1, 2, 3].map(|index| Pair.turned(index));
    assert_eq!(turned, [None, Some(2), Some(1), None]);
    assert_eq!(Workshop.turned(2), None, "there is no wall_y");
}

#[test]
fn a_blueprint_goes_up_or_says_why_not() {
    let mut land = workshop();
    put_blueprint(&mut land, at(0, 2), "/bench.png").expect("there is room");
    assert_eq!(land.entity_at(at(1, 2)), Some(&bench(0, 2)));
    let mut error = |cell, id| put_blueprint(&mut land, cell, id).expect_err(id);
    assert!(error(at(1, 2), "/post.png").contains("/bench.png is in the way"));
    assert!(error(at(0, 7), "/post.png").contains("dry and level"));
    assert!(error(at(1, 1), "wall_x").contains("nothing called wall_x"));
    assert!(error(at(9000, 0), "/post.png").contains("not made there"));
    assert_eq!(land.entity_at(at(4, 0)), Some(&post(4, 0)));
}
