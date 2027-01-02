use super::*;

const CELL: WorldCoord = WorldCoord { x: 3, y: -4 };

#[test]
fn a_world_starts_as_it_was_made() {
    let dressing = Dressing::default();
    assert!(dressing.is_empty());
    assert_eq!(dressing.at(CELL), CellDressing::default());
}

#[test]
fn a_colour_and_a_top_are_chosen_apart() {
    let mut dressing = Dressing::default();
    dressing.set_tint(CELL, Some(2));
    dressing.set_top(CELL, Some(None));
    assert_eq!(dressing.tint(CELL), Some(2));
    assert_eq!(dressing.top(CELL), Some(None));
    dressing.set_tint(CELL, None);
    assert_eq!(
        (dressing.tint(CELL), dressing.top(CELL)),
        (None, Some(None))
    );
    dressing.set_top(CELL, None);
    assert!(dressing.is_empty(), "nothing is kept of an empty cell");
}

#[test]
fn a_cleared_cell_says_whether_it_had_anything() {
    let mut dressing = Dressing::default();
    dressing.set_top(CELL, Some(Some(1)));
    assert!(dressing.clear(CELL));
    assert!(!dressing.clear(CELL));
}

#[test]
fn a_cell_off_the_world_is_left_alone() {
    let mut dressing = Dressing::default();
    let off = WorldCoord { x: i32::MAX, y: 0 };
    dressing.set_tint(off, Some(1));
    assert!(dressing.is_empty());
    assert!(!dressing.clear(off));
}

#[test]
fn it_goes_to_a_save_and_back() {
    let mut dressing = Dressing::default();
    dressing.set_tint(CELL, Some(2));
    dressing.set_top(WorldCoord { x: 0, y: 1 }, Some(None));
    dressing.set_top(WorldCoord { x: 40, y: 1 }, Some(Some(5)));
    let saved = serde_json::to_string(&dressing).expect("it is plain data");
    assert_eq!(
        saved,
        r#"[{"x":3,"y":-4,"tint":2},{"x":0,"y":1,"top":-1},{"x":40,"y":1,"top":5}]"#
    );
    let back: Dressing = serde_json::from_str(&saved).expect("it was just written");
    assert_eq!(serde_json::to_string(&back).expect("the same"), saved);
    assert!(serde_json::from_str::<Dressing>("3").is_err());
}
