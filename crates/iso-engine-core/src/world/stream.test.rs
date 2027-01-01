use super::*;

const fn chunk(cx: i32, cy: i32) -> ChunkCoord {
    ChunkCoord { cx, cy }
}

fn targets(focus: &[ChunkCoord]) -> StreamTargets {
    let mut targets = StreamTargets::new(ChunkRadii::DEFAULT);
    targets.set_focus(focus);
    targets
}

#[test]
fn nothing_is_asked_for_without_a_focus() {
    let targets = targets(&[]);
    assert!(targets.needed().is_empty() && targets.ahead().is_empty());
    assert!(!targets.keeps(chunk(0, 0)));
}

#[test]
fn chunks_are_asked_for_nearest_first() {
    let targets = targets(&[chunk(4, -2)]);
    assert_eq!(targets.needed().len(), 9);
    assert_eq!(targets.ahead().len(), 25);
    assert_eq!(targets.ahead()[0], chunk(4, -2));
    let away = |coord: &ChunkCoord| distance(*coord, chunk(4, -2));
    assert!(targets.ahead().is_sorted_by_key(away));
}

#[test]
fn two_focuses_share_the_chunks_between_them() {
    let targets = targets(&[chunk(0, 0), chunk(1, 0)]);
    assert_eq!(targets.needed().len(), 12);
    assert!(targets.keeps(chunk(4, 0)) && !targets.keeps(chunk(5, 0)));
}

#[test]
fn moving_the_focus_moves_what_is_asked_for() {
    let mut targets = targets(&[chunk(0, 0)]);
    targets.set_focus(&[chunk(9, 9)]);
    assert_eq!(targets.focus(), [chunk(9, 9)]);
    assert!(!targets.needed().contains(&chunk(0, 0)));
}

#[test]
fn the_farthest_chunk_goes_first_and_ties_go_by_position() {
    let targets = targets(&[chunk(0, 0)]);
    let mut far = [chunk(5, 0), chunk(-9, 1), chunk(0, 9), chunk(-9, 0)];
    far.sort_by_key(|&coord| targets.unload_order(coord));
    assert_eq!(far, [chunk(-9, 0), chunk(-9, 1), chunk(0, 9), chunk(5, 0)]);
}
