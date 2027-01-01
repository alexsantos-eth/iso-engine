use super::*;

#[test]
fn dry_column_has_ground_support_and_grass_top() {
    let column = TerrainColumn {
        coord: WorldCoord { x: 2, y: -1 },
        elevation: 2,
        surface: BasicMaterial::Cover,
        walkable: true,
    };
    assert_eq!(column.material_at(3), None);
    assert_eq!(column.material_at(2), Some(BasicMaterial::Cover));
    assert_eq!(column.material_at(1), Some(BasicMaterial::Bare));
    assert_eq!(
        column
            .blocks_from(-1)
            .map(|block| block.material)
            .collect::<Vec<_>>(),
        vec![
            BasicMaterial::Bare,
            BasicMaterial::Bare,
            BasicMaterial::Bare,
            BasicMaterial::Cover
        ]
    );
}

#[test]
fn water_column_stays_below_sea_level() {
    let column = TerrainColumn {
        coord: WorldCoord { x: 0, y: 0 },
        elevation: -1,
        surface: BasicMaterial::Water,
        walkable: false,
    };
    assert_eq!(
        column
            .blocks_from(-3)
            .map(|block| (block.elevation, block.material))
            .collect::<Vec<_>>(),
        vec![
            (-3, BasicMaterial::Water),
            (-2, BasicMaterial::Water),
            (-1, BasicMaterial::Water)
        ]
    );
    assert_eq!(column.material_at(0), None);
}

#[test]
fn a_dry_sand_column_has_a_ground_support() {
    let column = TerrainColumn {
        coord: WorldCoord { x: 0, y: 0 },
        elevation: 0,
        surface: BasicMaterial::Shore,
        walkable: true,
    };
    assert_eq!(column.material_at(0), Some(BasicMaterial::Shore));
    assert_eq!(column.material_at(-1), Some(BasicMaterial::Bare));
}

#[test]
fn only_stairs_and_ice_refuse_to_bear_entities() {
    for material in [
        BasicMaterial::Water,
        BasicMaterial::Shore,
        BasicMaterial::Bare,
        BasicMaterial::Cover,
        BasicMaterial::Road,
    ] {
        assert!(material.bears_entities(), "{material:?}");
    }
    assert!(!BasicMaterial::Stairs.bears_entities());
}
