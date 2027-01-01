use super::*;
use crate::grid::WorldCoord;
use crate::terrain::{TerrainColumn, TerrainConfig, TerrainGenerator, connection_mask, is_road};

/// A volcanic game: none of its materials is the engine's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Volcano {
    Lava,
    Ash,
    Basalt,
    Moss,
    Planks,
    Ladder,
}

impl Material for Volcano {
    fn kind(self) -> MaterialKind {
        match self {
            Self::Lava => MaterialKind::Liquid,
            Self::Planks => MaterialKind::Road,
            Self::Ladder => MaterialKind::Stairs,
            Self::Ash | Self::Basalt | Self::Moss => MaterialKind::Solid,
        }
    }

    fn below(self) -> Self {
        match self {
            Self::Lava => Self::Lava,
            _ => Self::Basalt,
        }
    }
}

const SURFACES: LandSurfaces<Volcano> = LandSurfaces {
    water: Volcano::Lava,
    shore: Volcano::Ash,
    bare: Volcano::Basalt,
    cover: Volcano::Moss,
};

#[test]
fn the_engines_materials_fill_their_columns_with_earth_or_water() {
    for material in [
        TerrainMaterial::Sand,
        TerrainMaterial::Ground,
        TerrainMaterial::Grass,
        TerrainMaterial::Path,
        TerrainMaterial::Stairs,
        TerrainMaterial::Ice,
    ] {
        assert_eq!(material.below(), TerrainMaterial::Ground);
        assert_ne!(material.kind(), MaterialKind::Liquid);
    }
    assert_eq!(TerrainMaterial::Water.below(), TerrainMaterial::Water);
    assert_eq!(TerrainMaterial::Water.kind(), MaterialKind::Liquid);
}

#[test]
fn nothing_stands_on_stairs_or_ice() {
    let bears = |material| <TerrainMaterial as Material>::bears_entities(material);
    assert!(!bears(TerrainMaterial::Stairs) && !bears(TerrainMaterial::Ice));
    assert!(bears(TerrainMaterial::Grass) && bears(TerrainMaterial::Path));
    assert!(Volcano::Moss.bears_entities() && !Volcano::Ladder.bears_entities());
}

#[test]
fn a_game_lays_its_own_materials_over_the_same_landscape() {
    let config = TerrainConfig::default();
    let ours = TerrainGenerator::with_surfaces(config, SURFACES).expect("a valid landscape");
    let engines = TerrainGenerator::new(config).expect("a valid landscape");
    let mut seen = Vec::new();
    for x in -80..80 {
        for y in -80..80 {
            let coord = WorldCoord { x, y };
            let (our, their) = (ours.column_at(coord), engines.column_at(coord));
            let expected = match their.surface {
                TerrainMaterial::Water => Volcano::Lava,
                TerrainMaterial::Sand => Volcano::Ash,
                TerrainMaterial::Ground => Volcano::Basalt,
                _ => Volcano::Moss,
            };
            assert_eq!(our.surface, expected);
            assert_eq!(
                (our.elevation, our.walkable),
                (their.elevation, their.walkable)
            );
            if !seen.contains(&expected) {
                seen.push(expected);
            }
        }
    }
    assert_eq!(seen.len(), 4, "the sample shows every surface");
}

#[test]
fn a_column_takes_its_filling_and_its_footing_from_the_material() {
    let at = WorldCoord { x: 0, y: 0 };
    let moss = TerrainColumn::new(at, 2, Volcano::Moss);
    assert!(moss.walkable);
    assert_eq!(moss.material_at(2), Some(Volcano::Moss));
    assert_eq!(moss.material_at(1), Some(Volcano::Basalt));
    let lava = TerrainColumn::new(at, -1, Volcano::Lava);
    assert!(!lava.walkable);
    assert_eq!(lava.material_at(-3), Some(Volcano::Lava));
}

#[test]
fn the_games_roads_join_like_the_engines() {
    assert!(is_road(Volcano::Planks) && is_road(Volcano::Ladder) && !is_road(Volcano::Ash));
    let mask = connection_mask(WorldCoord { x: 0, y: 0 }, |at| match (at.x, at.y) {
        (1, 0) => Some(Volcano::Planks),
        (0, -1) => Some(Volcano::Ladder),
        _ => Some(Volcano::Moss),
    });
    assert_eq!(mask, 0b1001);
}

#[test]
fn the_defaults_are_the_engines_own_materials() {
    assert_eq!(LandSurfaces::default(), LandSurfaces::DEFAULT);
    assert_eq!(RoadSurfaces::default(), RoadSurfaces::DEFAULT);
    assert_eq!(RoadSurfaces::DEFAULT.stairs, TerrainMaterial::Stairs);
}

#[test]
fn only_ice_is_slippery() {
    assert_eq!(TerrainMaterial::Ice.grip(), 0.2);
    assert_eq!(TerrainMaterial::Grass.grip(), 1.0);
}
