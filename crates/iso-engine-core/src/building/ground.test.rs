//! Tests for the ground something can be built on and for what has to be near.

use super::*;
use crate::terrain::BasicMaterial;

const fn at(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

/// Grass that goes up a block at `x` 3, with water at `x` 0 and stairs at `x` 5. It ends at `x` 7.
fn hill(cell: WorldCoord) -> Option<TerrainColumn<BasicMaterial>> {
    let (elevation, surface) = match cell.x {
        0 => (-1, BasicMaterial::Water),
        5 => (1, BasicMaterial::Stairs),
        ..3 => (0, BasicMaterial::Cover),
        _ => (1, BasicMaterial::Cover),
    };
    (cell.x < 7).then(|| TerrainColumn::new(cell, elevation, surface))
}

#[test]
fn something_stands_on_dry_ground_of_one_level() {
    assert_eq!(level_ground(&[at(1, 0), at(2, 0)], hill), Some(0));
    assert_eq!(level_ground(&[at(3, 0), at(4, 0)], hill), Some(1));
    assert_eq!(level_ground(&[at(2, 0), at(3, 0)], hill), None, "a step");
    assert_eq!(level_ground(&[at(0, 0)], hill), None, "water");
    assert_eq!(level_ground(&[at(5, 0)], hill), None, "stairs");
    assert_eq!(level_ground(&[at(6, 0), at(7, 0)], hill), None, "no world");
    assert_eq!(level_ground(&[], hill), None);
}

#[test]
fn near_is_a_square() {
    let places = [at(9, 9), at(-4, 3)];
    assert!(is_near(at(0, 0), 4, places));
    assert!(!is_near(at(0, 0), 3, places));
    assert!(!is_near(at(0, 0), 3, []));
}
