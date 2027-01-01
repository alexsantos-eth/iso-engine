use super::{connection_mask, is_wide_road, narrow_road_mask};
use crate::grid::WorldCoord;
use crate::terrain::BasicMaterial;
use std::collections::HashMap;

fn columns(pairs: &[(i32, i32, BasicMaterial)]) -> HashMap<(i32, i32), BasicMaterial> {
    pairs
        .iter()
        .map(|&(x, y, material)| ((x, y), material))
        .collect()
}

#[test]
fn a_lone_path_has_no_connections() {
    let map = columns(&[(0, 0, BasicMaterial::Road)]);
    let mask = connection_mask(WorldCoord { x: 0, y: 0 }, |at| {
        map.get(&(at.x, at.y)).copied()
    });
    assert_eq!(mask, 0);
}

#[test]
fn each_path_neighbour_sets_its_own_bit() {
    let centre = WorldCoord { x: 4, y: 7 };
    for (dx, dy, bit) in [(1, 0, 1), (0, 1, 2), (-1, 0, 4), (0, -1, 8)] {
        let map = columns(&[
            (centre.x, centre.y, BasicMaterial::Road),
            (centre.x + dx, centre.y + dy, BasicMaterial::Road),
        ]);
        let mask = connection_mask(centre, |at| map.get(&(at.x, at.y)).copied());
        assert_eq!(mask, bit, "a neighbour at ({dx}, {dy}) sets bit {bit}");
    }
}

#[test]
fn all_sixteen_masks_are_reachable() {
    let centre = WorldCoord { x: 0, y: 0 };
    for mask in 0..16u8 {
        let mut map = columns(&[(0, 0, BasicMaterial::Road)]);
        for (dx, dy, bit) in [(1, 0, 1u8), (0, 1, 2), (-1, 0, 4), (0, -1, 8)] {
            if mask & bit != 0 {
                map.insert((dx, dy), BasicMaterial::Road);
            }
        }
        let got = connection_mask(centre, |at| map.get(&(at.x, at.y)).copied());
        assert_eq!(got, mask);
    }
}

#[test]
fn non_path_and_missing_neighbours_are_not_joined() {
    let centre = WorldCoord { x: 0, y: 0 };
    let map = columns(&[
        (1, 0, BasicMaterial::Cover),
        (0, 1, BasicMaterial::Bare),
        (-1, 0, BasicMaterial::Water),
        (0, -1, BasicMaterial::Shore),
    ]);
    let mask = connection_mask(centre, |at| map.get(&(at.x, at.y)).copied());
    assert_eq!(mask, 0);
}

#[test]
fn a_flight_of_stairs_joins_like_any_other_road_block() {
    let centre = WorldCoord { x: 0, y: 0 };
    let map = columns(&[
        (0, 0, BasicMaterial::Road),
        (1, 0, BasicMaterial::Stairs),
        (0, -1, BasicMaterial::Stairs),
    ]);
    let mask = connection_mask(centre, |at| map.get(&(at.x, at.y)).copied());
    assert_eq!(mask, 1 | 8);
}

#[test]
fn a_cell_in_a_square_of_four_road_cells_is_part_of_a_wide_road() {
    let road = |x: i32, y: i32| (0..=3).contains(&x) && (0..=1).contains(&y);
    let at = |coord: WorldCoord| {
        Some(if road(coord.x, coord.y) {
            BasicMaterial::Road
        } else {
            BasicMaterial::Cover
        })
    };
    assert!(is_wide_road(WorldCoord { x: 2, y: 1 }, at));
    assert!(is_wide_road(WorldCoord { x: 0, y: 0 }, at));
    assert!(!is_wide_road(WorldCoord { x: 5, y: 0 }, at));
    let thin = |coord: WorldCoord| {
        Some(if coord.y == 0 {
            BasicMaterial::Road
        } else {
            BasicMaterial::Cover
        })
    };
    assert!(!is_wide_road(WorldCoord { x: 2, y: 0 }, thin));
}

#[test]
fn a_wide_road_joins_a_narrow_one_on_the_side_that_is_not_wide() {
    let mut cells = vec![];
    for x in 0..=1 {
        for y in 0..=1 {
            cells.push((x, y, BasicMaterial::Road));
        }
    }
    cells.push((2, 0, BasicMaterial::Road));
    let map = columns(&cells);
    let at = |c: WorldCoord| map.get(&(c.x, c.y)).copied();
    let wide_cell = WorldCoord { x: 1, y: 0 };
    assert!(is_wide_road(wide_cell, at));
    assert_eq!(connection_mask(wide_cell, at), 1 | 2 | 4);
    assert_eq!(narrow_road_mask(wide_cell, at), 1);
    assert_eq!(narrow_road_mask(WorldCoord { x: 0, y: 0 }, at), 0);
}
