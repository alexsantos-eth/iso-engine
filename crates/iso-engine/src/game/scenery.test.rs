use iso_engine_core::grid::{ChunkCoord, ChunkGrid};
use iso_engine_core::terrain::{BasicMaterial, TerrainColumn, TerrainConfig};
use iso_engine_core::world::{PlacedAtOnce, SavedEntity, WorldEntity};

use super::*;

/// A post on one cell, or a bench along three.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thing {
    pub cell: WorldCoord,
    pub bench: bool,
}

pub const fn at(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

pub const fn post(x: i32, y: i32) -> Thing {
    Thing {
        cell: at(x, y),
        bench: false,
    }
}

pub const fn bench(x: i32, y: i32) -> Thing {
    Thing {
        cell: at(x, y),
        bench: true,
    }
}

impl WorldEntity for Thing {
    fn cell(&self) -> WorldCoord {
        self.cell
    }

    fn covers(&self, cell: WorldCoord) -> bool {
        Meadow.footprint(self).cells(self.cell).contains(&cell)
    }
}

/// Flat grass with a lake from the row 6 on, and a post four cells from the corner of each chunk.
pub struct Meadow;

impl WorldContent for Meadow {
    type Material = BasicMaterial;
    type Entity = Thing;
    type Task = PlacedAtOnce<Thing>;

    fn terrain(&self, grid: ChunkGrid, chunk: ChunkCoord) -> Vec<TerrainColumn> {
        let columns = grid.columns(chunk).map(|cell| {
            if cell.y < 6 {
                TerrainColumn::new(cell, 0, BasicMaterial::Cover)
            } else {
                TerrainColumn::new(cell, -1, BasicMaterial::Water)
            }
        });
        columns.collect()
    }

    fn place(&self, _: ChunkCoord, columns: Vec<TerrainColumn>) -> Self::Task {
        let corner = columns[0].coord;
        PlacedAtOnce::new(columns, vec![post(corner.x + 4, corner.y)])
    }

    fn save_entity(&self, thing: &Thing) -> SavedEntity {
        SavedEntity {
            instance_id: format!("{},{}", thing.cell.x, thing.cell.y),
            blueprint_id: self.source(thing).to_owned(),
            x: thing.cell.x,
            y: thing.cell.y,
            elevation: 0,
            state: serde_json::Value::Null,
        }
    }

    fn restore_entity(&self, saved: &SavedEntity) -> Option<Thing> {
        let bench = match saved.blueprint_id.as_str() {
            "/bench.png" => true,
            "/post.png" => false,
            _ => return None,
        };
        let cell = at(saved.x, saved.y);
        Some(Thing { cell, bench })
    }
}

impl Scenery for Meadow {
    fn source<'a>(&'a self, thing: &'a Thing) -> &'a str {
        if thing.bench {
            "/bench.png"
        } else {
            "/post.png"
        }
    }

    fn footprint(&self, thing: &Thing) -> Footprint {
        let length = if thing.bench { 3 } else { 1 };
        Footprint::new(length, 1, iso_engine_core::footprint::FootprintAxis::X)
    }

    fn obstacle(&self, thing: &Thing, cell: WorldCoord) -> Option<Obstacle> {
        // Whoever gets to the far end of a bench can go through it.
        (cell.x - thing.cell.x < 2).then_some(Obstacle::WALL)
    }

    fn shine(&self, thing: &Thing) -> Option<Shine> {
        thing.bench.then_some(Shine::FIRE)
    }
}

/// Only what a world has to say.
struct Plain;

impl WorldContent for Plain {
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

impl Scenery for Plain {
    fn source<'a>(&'a self, _: &'a Thing) -> &'a str {
        "/post.png"
    }
}

#[test]
fn a_world_only_has_to_name_its_artwork() {
    let thing = post(1, 2);
    assert_eq!(Plain.source(&thing), "/post.png");
    assert_eq!(Plain.footprint(&thing), Footprint::default());
    assert_eq!(Plain.obstacle(&thing, thing.cell), None);
    assert!(Plain.steps_aside(&thing));
    assert_eq!(Plain.shine(&thing), None);
    assert_eq!(Plain.wind_at(thing.cell), 1.0);
}

#[test]
fn what_is_wide_is_not_mirrored_unless_it_says_how() {
    assert_eq!(Meadow.mirrored(&post(0, 0)), Mirrored::Standing);
    assert_eq!(Meadow.mirrored(&bench(0, 0)), Mirrored::Nothing);
}

#[test]
fn a_generator_is_a_world_with_nothing_on_it() {
    fn is_scenery(_: &impl Scenery) {}
    let generator: TerrainGenerator =
        TerrainGenerator::new(TerrainConfig::default()).expect("a valid landscape");
    is_scenery(&generator);
}
