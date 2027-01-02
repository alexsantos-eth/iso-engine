//! Tests for where the artwork of a hand goes.

use super::*;

const SHEET: HandSheet = HandSheet {
    columns: 4,
    rows: 2,
    tip: (0.25, 0.1),
};
const HAND: Hand = Hand {
    at: (100.0, 50.0),
    press: 0.0,
    left: false,
    above: false,
};

#[test]
fn the_cells_go_from_the_finger_up_to_the_finger_down() {
    let cell = |press| SHEET.cell(&Hand { press, ..HAND });
    assert_eq!([cell(0.0), cell(0.5), cell(1.0)], [(0, 0), (0, 1), (3, 1)]);
    assert_eq!(cell(7.0), (3, 1));
}

#[test]
fn the_fingertip_is_where_it_touches() {
    let right = SHEET.place(&HAND, 40.0);
    assert_eq!((right.x, right.y), (90.0, 46.0));
    let left = Hand { left: true, ..HAND };
    assert_eq!(SHEET.place(&left, 40.0).x, 70.0);
}

#[test]
fn a_hand_from_above_turns_towards_the_middle() {
    assert_eq!(HandSheet::turn(&HAND), 0.0);
    let above = |left| {
        HandSheet::turn(&Hand {
            left,
            above: true,
            ..HAND
        })
    };
    assert!(above(true) > 1.5 && above(false) < -1.5);
}
