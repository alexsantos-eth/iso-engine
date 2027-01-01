use super::*;
use crate::grid::ChunkGrid;
use crate::world::parse_world_save;
use serde_json::json;

fn chunk(cx: i32, cy: i32) -> SavedChunk {
    SavedChunk {
        cx,
        cy,
        columns: Vec::new(),
        entities: Vec::new(),
        changes: json!({ "mined": [cx] }),
    }
}

fn places<'a>(chunks: impl Iterator<Item = &'a SavedChunk>) -> Vec<(i32, i32)> {
    chunks.map(|chunk| (chunk.cx, chunk.cy)).collect()
}

#[test]
fn a_generated_chunk_is_kept_and_not_generated_again() {
    let mut archive = ChunkArchive::new();
    assert_eq!(archive.get_or_generate(-1, 2, chunk), Ok(chunk(-1, 2)));
    let again = archive.get_or_generate(-1, 2, |_, _| unreachable!("it is kept"));
    assert_eq!(again, Ok(chunk(-1, 2)));
    assert_eq!(archive.get(0, 0), None);
}

#[test]
fn a_chunk_generated_for_another_place_is_refused() {
    let mut archive = ChunkArchive::new();
    let result = archive.get_or_generate(0, 0, |_, _| chunk(1, 0));
    assert!(matches!(result, Err(SaveError::InvalidStructure { .. })));
    assert_eq!(archive.get(1, 0), None);
}

#[test]
fn putting_a_chunk_replaces_the_older_copy() {
    let mut archive = ChunkArchive::new();
    archive.put(chunk(0, 0));
    archive.put(SavedChunk {
        changes: json!({}),
        ..chunk(0, 0)
    });
    assert_eq!(archive.chunks().count(), 1);
    assert_eq!(archive.get(0, 0).expect("kept").changes, json!({}));
}

#[test]
fn a_snapshot_goes_row_by_row_and_opens_as_the_same_archive() {
    let mut archive = ChunkArchive::new();
    for (cx, cy) in [(2, 1), (3, 0), (-1, 0)] {
        archive.put(chunk(cx, cy));
    }
    let save = archive.snapshot(json!({ "x": 3 }), json!({ "clock": { "tick": 42 } }));
    assert_eq!(places(save.chunks.iter()), [(-1, 0), (3, 0), (2, 1)]);
    assert_eq!(save.player, json!({ "x": 3 }));
    assert_eq!(save.systems, json!({ "clock": { "tick": 42 } }));

    let written = serde_json::to_value(&save).expect("plain data");
    let reopened = ChunkArchive::restore(&parse_world_save(&written).expect("just written"));
    assert_eq!(places(reopened.chunks()), places(archive.chunks()));
    assert_eq!(reopened.get(3, 0), Some(chunk(3, 0)));
}

#[test]
fn a_game_may_write_its_own_format() {
    let format = SaveFormat {
        name: "volcano",
        version: 7,
        grid: ChunkGrid::DEFAULT,
    };
    let archive = ChunkArchive::restore(&format.save(vec![chunk(0, 0)], json!({}), json!({})));
    let save = archive.snapshot_with(format, json!({}), json!({}));
    assert_eq!((save.format.as_str(), save.schema_version), ("volcano", 7));
}
