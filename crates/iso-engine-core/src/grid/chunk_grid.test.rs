use super::*;

fn small() -> ChunkGrid {
    ChunkGrid::new(8).expect("eight columns")
}

#[test]
fn a_chunk_has_at_least_one_column() {
    assert_eq!(ChunkGrid::new(0), Err(InvalidChunkSize(0)));
    let message = ChunkGrid::new(-4).unwrap_err().to_string();
    assert!(message.contains("-4"), "{message}");
    assert_eq!(ChunkGrid::new(1).map(ChunkGrid::area), Ok(1));
}

#[test]
fn the_default_is_the_size_of_the_free_functions() {
    assert_eq!(ChunkGrid::default(), ChunkGrid::DEFAULT);
    assert_eq!(ChunkGrid::DEFAULT.size(), CHUNK_SIZE);
}

#[test]
fn every_column_belongs_to_the_chunk_that_lists_it() {
    let grid = small();
    for chunk in [ChunkCoord { cx: 0, cy: 0 }, ChunkCoord { cx: -2, cy: 3 }] {
        let columns: Vec<WorldCoord> = grid.columns(chunk).collect();
        assert_eq!(columns.len(), grid.area());
        for (index, &coord) in columns.iter().enumerate() {
            assert_eq!(grid.chunk_of(coord), chunk);
            assert_eq!(grid.index_of(coord), index);
            assert_eq!(grid.world_of(chunk, grid.local_of(coord)), coord);
        }
    }
}

#[test]
fn a_rectangle_touches_more_chunks_when_they_are_smaller() {
    let rect = WorldRect {
        min_x: -1,
        min_y: 0,
        max_x: 15,
        max_y: 8,
    };
    assert_eq!(ChunkGrid::DEFAULT.chunks_in(rect).len(), 2);
    assert_eq!(small().chunks_in(rect).len(), 6);
    let inverted = WorldRect { max_x: -9, ..rect };
    assert!(small().chunks_in(inverted).is_empty());
}
