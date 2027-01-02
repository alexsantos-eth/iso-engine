//! Tests for the colours of the minimap.

use super::*;
use crate::grid::WorldCoord;

const MAP: MinimapConfig = MinimapConfig {
    unseen: [1, 2, 3],
    ..MinimapConfig::DEFAULT
};

fn pixel(bytes: &[u8], index: usize) -> [u8; 4] {
    bytes[index * 4..index * 4 + 4].try_into().unwrap()
}

#[test]
fn the_edge_is_round_and_the_undiscovered_has_its_colour() {
    let grid = MapGrid::sample(WorldCoord { x: 0, y: 0 }, 2, |_| None::<()>);
    let bytes = MAP.paint(&grid, |()| ([9; 3], 0));
    assert_eq!(bytes.len(), 25 * 4);
    assert_eq!(pixel(&bytes, 0)[3], 0);
    assert_eq!(pixel(&bytes, 12), [1, 2, 3, 255]);
}

#[test]
fn each_column_has_the_colour_of_its_look() {
    let grid = MapGrid::sample(WorldCoord { x: 0, y: 0 }, 2, |cell| Some(cell.x));
    let bytes = MAP.paint(&grid, |x| ([if *x > 0 { 200 } else { 50 }; 3], 0));
    assert_eq!(pixel(&bytes, 12), [50, 50, 50, 255]);
    assert_eq!(pixel(&bytes, 13), [200, 200, 200, 255]);
}

#[test]
fn higher_is_lighter_within_limits() {
    let mid = [100, 100, 100];
    assert_eq!(MAP.shade(mid, 0), mid);
    assert_eq!(MAP.shade(mid, 4), [120; 3]);
    assert_eq!(MAP.shade(mid, -4), [80; 3]);
    assert_eq!(MAP.shade(mid, -1000), [70; 3]);
    assert_eq!(MAP.shade([200, 100, 0], 1000), [255, 130, 0]);
}

#[test]
fn a_flat_map_is_a_matter_of_configuration() {
    let flat = MinimapConfig {
        shade_step: 0.0,
        ..MinimapConfig::default()
    };
    assert_eq!(flat.shade([100; 3], 4), [100; 3]);
}
