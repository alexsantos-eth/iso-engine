use super::*;
use crate::footprint::{Footprint, FootprintAxis};
use crate::terrain::TerrainMaterial;
use crate::wfc::SimpleBlueprint;

const fn at(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

fn column(x: i32, y: i32, surface: TerrainMaterial, elevation: i32) -> TerrainColumn {
    TerrainColumn {
        coord: at(x, y),
        elevation,
        surface,
        walkable: true,
    }
}

#[test]
fn columns_are_found_wherever_the_chunk_is() {
    let columns = [
        column(-3, 7, TerrainMaterial::Grass, 0),
        column(-1, 9, TerrainMaterial::Grass, 0),
    ];
    let ground = Ground::of(&columns);
    assert_eq!(ground.index(at(-3, 7)), Some(0));
    assert_eq!(ground.index(at(-1, 9)), Some(1));
    for missing in [at(-2, 8), at(-4, 7), at(0, 9), at(-1, 10)] {
        assert_eq!(ground.index(missing), None);
    }
    assert_eq!(Ground::of::<TerrainMaterial>(&[]).index(at(0, 0)), None);
}

#[test]
fn a_footprint_fits_when_every_cell_does() {
    let columns = [
        column(0, 0, TerrainMaterial::Grass, 0),
        column(1, 0, TerrainMaterial::Grass, 0),
        column(2, 0, TerrainMaterial::Water, -1),
    ];
    let ground = Ground::of(&columns);
    let log = SimpleBlueprint {
        id: "log".to_owned(),
        footprint: Footprint::new(2, 1, FootprintAxis::X),
        surfaces: vec![TerrainMaterial::Grass],
    };
    let mut cells = Vec::new();
    assert!(ground.footprint(&columns, at(0, 0), &log, &mut cells));
    assert_eq!(cells, [0, 1]);
    assert!(!ground.footprint(&columns, at(1, 0), &log, &mut cells));
    assert!(!ground.footprint(&columns, at(2, 0), &log, &mut cells));
}

#[test]
fn liquid_does_not_count_for_the_level() {
    let columns = [
        column(0, 0, TerrainMaterial::Water, -1),
        column(1, 0, TerrainMaterial::Sand, 2),
        column(2, 0, TerrainMaterial::Grass, 2),
        column(3, 0, TerrainMaterial::Grass, 3),
    ];
    assert_eq!(level_of(&columns, &[0, 1, 2]), Some(2));
    assert_eq!(level_of(&columns, &[2, 3]), None);
    assert_eq!(level_of(&columns, &[0]), Some(0));
}
