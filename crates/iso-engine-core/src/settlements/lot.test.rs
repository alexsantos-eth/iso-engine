use super::*;

const LOT: Lot = Lot {
    anchor: WorldCoord { x: 4, y: -2 },
    span: 2,
    zone: 1,
    block: WorldCoord { x: 4, y: -4 },
    must: None,
};

#[test]
fn a_lot_has_its_side_squared_in_columns() {
    let cells: Vec<_> = LOT.cells().map(|cell| (cell.x, cell.y)).collect();
    assert_eq!(cells, [(4, -2), (5, -2), (4, -1), (5, -1)]);
}

#[test]
fn a_building_stands_at_the_back_if_it_fits() {
    let at = |size| LOT.back(size).map(|cell| (cell.x, cell.y));
    assert_eq!(at((1, 1)), Some((5, -1)));
    assert_eq!(at((2, 1)), Some((4, -1)));
    assert_eq!(at((2, 2)), Some((4, -2)));
    assert_eq!(at((3, 1)), None);
}
