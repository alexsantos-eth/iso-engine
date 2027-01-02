//! Tests for reading the columns around a place.

use super::*;

const ORIGIN: WorldCoord = WorldCoord { x: 0, y: 0 };

#[test]
fn it_is_a_square_of_twice_the_radius_plus_one() {
    let grid = MapGrid::sample(ORIGIN, 4, |_| None::<()>);
    assert_eq!((grid.radius(), grid.side()), (4, 9));
    assert_eq!(grid.cells().len(), 81);
    assert_eq!(MapGrid::sample(ORIGIN, 0, |_| None::<()>).side(), 3);
}

#[test]
fn the_corners_are_outside_and_undiscovered_columns_unseen() {
    let grid = MapGrid::sample(ORIGIN, 4, |_| None::<()>);
    assert_eq!(grid.cells()[0], MapCell::Outside);
    assert_eq!(grid.cells()[80], MapCell::Outside);
    assert_eq!(grid.cells()[40], MapCell::Unseen);
}

#[test]
fn the_middle_is_the_centre_with_x_to_the_right_and_y_up() {
    let centre = WorldCoord { x: 7, y: -3 };
    let grid = MapGrid::sample(centre, 3, |cell| Some((cell.x, cell.y)));
    let at = |across: usize, down: usize| grid.cells()[down * 7 + across];
    assert_eq!(at(3, 3), MapCell::Land((7, -3)));
    assert_eq!(at(4, 3), MapCell::Land((8, -3)));
    assert_eq!(at(3, 2), MapCell::Land((7, -2)));
}
