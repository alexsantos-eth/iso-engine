use super::*;
use crate::shadows::world::tests::{Land, cell, chunk};

const AREA: MapArea = MapArea {
    min_x: 0,
    min_y: 0,
    max_x: 2,
    max_y: 1,
};

#[test]
fn a_cell_is_covered_when_any_texel_of_it_is() {
    let mut map = ShadowMap::new(AREA, 4);
    map.alpha[(5 * map.width + 7) as usize] = 1;
    assert!(is_covered(&map, cell(1, 1)));
    assert!(!is_covered(&map, cell(0, 1)) && !is_covered(&map, cell(2, 1)));
    assert!(!is_covered(&map, cell(1, 0)));
    assert!(!is_covered(&map, cell(9, 9)), "off the map");
}

#[test]
fn an_area_has_its_corners() {
    assert!(contains(AREA, cell(0, 0)) && contains(AREA, cell(2, 1)));
    assert!(!contains(AREA, cell(3, 1)) && !contains(AREA, cell(0, -1)));
}

#[test]
fn the_step_has_a_side_and_so_do_the_stairs() {
    let land = Land::new(&[chunk(0, 0)], &[]);
    let walls = walls_of(&land, chunk(0, 0), 10.0);
    let along_x = |x| walls.iter().filter(|wall| wall.x == x).count();
    assert_eq!(along_x(6), 7, "all but the cell behind the stairs");
    let stairs = walls
        .iter()
        .filter(|wall| wall.material == MaterialKind::Stairs);
    assert_eq!(stairs.count(), 2);
    assert!(walls_of(&land, chunk(4, 4), 10.0).is_empty());
}
