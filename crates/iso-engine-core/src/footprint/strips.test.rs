use super::*;

#[test]
fn a_footprint_is_drawn_in_one_strip_per_screen_column() {
    assert_eq!(strip_count((1, 1)), 1);
    assert_eq!(strip_count((3, 1)), 3);
    assert_eq!(strip_count((2, 2)), 3);
    // One row: each strip stands on its own cell, whichever way the strips run.
    assert_eq!(strip_cell((3, 1), true, 2), (2, 0));
    assert_eq!(strip_cell((1, 3), false, 1), (0, 1));
    // 2 x 2 from the left: the leftmost column holds one cell, the middle one two (the farther
    // keys the strip) and the rightmost one.
    assert_eq!(strip_origin((2, 2), true), (0, 1));
    assert_eq!(strip_cell((2, 2), true, 0), (0, 1));
    assert_eq!(strip_cell((2, 2), true, 1), (1, 1));
    assert_eq!(strip_cell((2, 2), true, 2), (1, 0));
    // …and from the right the same columns in the opposite order.
    assert_eq!(strip_origin((2, 2), false), (1, 0));
    assert_eq!(strip_cell((2, 2), false, 0), (1, 0));
    assert_eq!(strip_cell((2, 2), false, 1), (1, 1));
    assert_eq!(strip_cell((2, 2), false, 2), (0, 1));
}

#[test]
fn a_screen_column_lists_its_cells_from_the_nearest() {
    assert_eq!(strip_cells((2, 2), true, 1), vec![(0, 0), (1, 1)]);
    assert_eq!(strip_cells((2, 2), true, 0), vec![(0, 1)]);
    assert_eq!(strip_cells((2, 2), false, 2), vec![(0, 1)]);
    assert_eq!(strip_cells((3, 1), true, 2), vec![(2, 0)]);
    assert_eq!(strip_cell((2, 2), true, 1), (1, 1));
}
