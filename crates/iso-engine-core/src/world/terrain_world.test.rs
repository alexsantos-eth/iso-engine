use super::*;
use crate::terrain::{flat_chunk, flat_chunk_with};

const ORIGIN: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };
const WEST: ChunkCoord = ChunkCoord { cx: -1, cy: 0 };

fn meadow(chunk: ChunkCoord) -> Vec<TerrainColumn> {
    flat_chunk(chunk, 1, TerrainMaterial::Grass)
}

fn world() -> TerrainWorld {
    let mut world = TerrainWorld::new(ChunkGrid::DEFAULT);
    assert!(world.discover_chunk(ORIGIN, || meadow(ORIGIN)));
    world
}

#[test]
fn a_chunk_is_made_once_and_shown_apart() {
    let mut world = world();
    assert!(!world.discover_chunk(ORIGIN, || unreachable!("it is already there")));
    assert!(!world.is_visible(ORIGIN));
    assert!(world.show_chunk(ORIGIN) && world.is_visible(ORIGIN));
    assert!(!world.show_chunk(WEST) && !world.is_visible(WEST));
    world.hide_chunk(ORIGIN);
    assert!(world.is_discovered(ORIGIN) && world.visible_count() == 0);
}

#[test]
fn a_loaded_chunk_wins_over_the_one_that_was_there() {
    let mut world = world();
    assert!(!world.load_chunk(ORIGIN, flat_chunk(ORIGIN, 3, TerrainMaterial::Sand)));
    assert!(world.load_chunk(WEST, meadow(WEST)));
    let column = world.column_at(WorldCoord { x: 4, y: 5 });
    assert_eq!(column.map(|column| column.elevation), Some(3));
    assert_eq!(world.visible_chunks(), [WEST, ORIGIN]);
    assert_eq!(world.discovered_chunks(), [WEST, ORIGIN]);
    assert_eq!(world.discovered_chunks_unordered().count(), 2);
}

#[test]
fn unloading_hands_the_terrain_over() {
    let mut world = world();
    world.show_chunk(ORIGIN);
    assert_eq!(world.unload_chunk(ORIGIN), Some(meadow(ORIGIN)));
    assert_eq!(world.unload_chunk(ORIGIN), None);
    assert_eq!((world.discovered_count(), world.visible_count()), (0, 0));
    assert!(!world.replace_columns(ORIGIN, meadow(ORIGIN)));
}

#[test]
fn an_edit_changes_one_column_and_whether_it_can_be_walked() {
    let mut world = world();
    let at = WorldCoord { x: 31, y: 0 };
    assert_eq!(world.edit_column(at, -1, TerrainMaterial::Water), Ok(()));
    let edited = *world.column_at(at).expect("discovered");
    assert_eq!(
        edited,
        TerrainColumn::new(at, -1, TerrainMaterial::Water),
        "the column was replaced"
    );
    assert!(!edited.walkable);
    let changed = world.chunk(ORIGIN).expect("discovered").iter();
    assert_eq!(changed.filter(|column| column.elevation != 1).count(), 1);
}

#[test]
fn an_edit_that_makes_no_sense_is_refused() {
    let mut world = world();
    let here = WorldCoord { x: 0, y: 0 };
    let dry_pit = world.edit_column(here, -1, TerrainMaterial::Grass);
    let high_water = world.edit_column(here, 0, TerrainMaterial::Water);
    assert_eq!(dry_pit, Err(EditError::InvalidSurface));
    assert_eq!(high_water, Err(EditError::InvalidSurface));

    let away = WorldCoord { x: -1, y: 0 };
    let undiscovered = world.edit_column(away, 0, TerrainMaterial::Grass);
    assert_eq!(undiscovered, Err(EditError::Undiscovered(WEST)));
    assert!(EditError::InvalidSurface.to_string().contains("liquid"));
    assert!(
        EditError::Undiscovered(WEST)
            .to_string()
            .contains("(-1, 0)")
    );

    world.replace_columns(ORIGIN, Vec::new());
    let missing = world.edit_column(here, 0, TerrainMaterial::Grass);
    assert_eq!(missing, Err(EditError::Undiscovered(ORIGIN)));
}

#[test]
fn the_size_of_its_chunks_can_change() {
    let grid = ChunkGrid::new(8).expect("eight columns");
    let mut world = TerrainWorld::new(grid);
    let east = ChunkCoord { cx: 1, cy: 0 };
    world.load_chunk(east, flat_chunk_with(grid, east, 2, TerrainMaterial::Grass));
    assert_eq!(world.grid(), grid);
    let at = WorldCoord { x: 9, y: 7 };
    assert_eq!(world.column_at(at).map(|column| column.coord), Some(at));
    assert!(world.column_at(WorldCoord { x: 16, y: 0 }).is_none());
}
