use super::*;
use crate::terrain::{TerrainConfig, flat_chunk};

const ORIGIN: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };

struct Chest(WorldCoord);

impl WorldEntity for Chest {
    fn cell(&self) -> WorldCoord {
        self.0
    }
}

#[test]
fn an_entity_stands_on_one_cell_unless_it_says_otherwise() {
    let at = WorldCoord { x: 3, y: -2 };
    assert!(Chest(at).covers(at));
    assert!(!Chest(at).covers(WorldCoord { x: 4, y: -2 }));
}

#[test]
fn a_chunk_placed_at_once_takes_one_step_and_is_handed_over_once() {
    let columns = flat_chunk(ORIGIN, 1, TerrainMaterial::Grass);
    let chest = Chest(WorldCoord { x: 1, y: 1 });
    let mut task = PlacedAtOnce::new(columns.clone(), vec![chest]);
    let placed = task.step().expect("a single step");
    assert_eq!(placed.columns, columns);
    assert_eq!(placed.entities.len(), 1);
    assert!(task.step().is_none());
}

#[test]
fn a_generator_alone_is_a_world_of_bare_terrain() {
    let generator = TerrainGenerator::new(TerrainConfig::default()).expect("the defaults");
    let grid = ChunkGrid::new(8).expect("eight columns");
    let terrain = generator.terrain(grid, ORIGIN);
    assert_eq!(terrain.len(), 64);
    assert_eq!(terrain[9], generator.column_at(WorldCoord { x: 1, y: 1 }));

    let placed = generator.place(ORIGIN, terrain.clone()).step();
    let placed = placed.expect("a single step");
    assert_eq!(placed.columns, terrain);
    assert!(placed.entities.is_empty());

    let saved = SavedEntity {
        instance_id: "a".to_owned(),
        blueprint_id: "a".to_owned(),
        x: 0,
        y: 0,
        elevation: 0,
        state: serde_json::json!({}),
    };
    assert!(generator.restore_entity(&saved).is_none());
}
