use super::*;

const fn at(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

#[test]
fn a_footprint_covers_every_row_from_its_anchor() {
    let barn = Footprint::new(3, 2, FootprintAxis::X);
    assert_eq!((barn.size(), barn.cell_count()), ((3, 2), 6));
    let cells = barn.cells(at(10, 20));
    assert_eq!(cells[..3], [at(10, 20), at(11, 20), at(12, 20)]);
    assert_eq!(cells[3..], [at(10, 21), at(11, 21), at(12, 21)]);
}

#[test]
fn the_axis_turns_it() {
    let barn = Footprint::new(3, 2, FootprintAxis::Y);
    assert_eq!(barn.size(), (2, 3));
    assert_eq!(barn.cells(at(0, 0))[..3], [at(0, 0), at(0, 1), at(0, 2)]);
    assert!(!barn.strips_from_left());
    assert_eq!((barn.length(), barn.width()), (3, 2));
    assert_eq!(barn.axis(), FootprintAxis::Y);
}

#[test]
fn a_cell_and_its_offset_are_the_same_place() {
    for axis in [FootprintAxis::X, FootprintAxis::Y] {
        let plot = Footprint::new(4, 2, axis);
        for along in 0..4 {
            for across in 0..2 {
                let offset = plot.offset_of(along, across);
                assert_eq!(plot.slot_at(offset), Some((along, across)));
            }
        }
        let (nx, ny) = plot.size();
        for outside in [(-1, 0), (0, -1), (nx, 0), (0, ny)] {
            assert_eq!(plot.slot_at(outside), None);
        }
    }
}

#[test]
fn a_list_goes_by_cell_or_repeats_on_each_row() {
    let plot = Footprint::new(2, 2, FootprintAxis::X);
    assert_eq!(plot.entry_of(4, 1, 1), 3);
    assert_eq!(plot.entry_of(2, 1, 1), 1);
}

#[test]
fn nothing_is_smaller_than_a_cell() {
    assert_eq!(
        Footprint::new(0, -3, FootprintAxis::X),
        Footprint::default()
    );
    assert_eq!(Footprint::default().cells(at(5, 5)), [at(5, 5)]);
}
