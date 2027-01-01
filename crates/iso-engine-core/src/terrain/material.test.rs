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

    fn grip(self) -> f64 {
        if self == Self::Ash { 0.5 } else { 1.0 }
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
        BasicMaterial::Shore,
        BasicMaterial::Bare,
        BasicMaterial::Cover,
        BasicMaterial::Road,
        BasicMaterial::Stairs,
    ] {
        assert_eq!(material.below(), BasicMaterial::Bare);
        assert_ne!(material.kind(), MaterialKind::Liquid);
    }
    assert_eq!(BasicMaterial::Water.below(), BasicMaterial::Water);
    assert_eq!(BasicMaterial::Water.kind(), MaterialKind::Liquid);
}

#[test]
fn nothing_stands_on_stairs() {
    let bears = |material| <BasicMaterial as Material>::bears_entities(material);
    assert!(!bears(BasicMaterial::Stairs));
    assert!(bears(BasicMaterial::Cover) && bears(BasicMaterial::Road));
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
                BasicMaterial::Water => Volcano::Lava,
                BasicMaterial::Shore => Volcano::Ash,
                BasicMaterial::Bare => Volcano::Basalt,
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
    assert_eq!(RoadSurfaces::DEFAULT.stairs, BasicMaterial::Stairs);
}

#[test]
fn a_material_is_slippery_only_when_the_game_says_so() {
    assert_eq!(Volcano::Ash.grip(), 0.5);
    assert_eq!(Volcano::Moss.grip(), 1.0);
    assert_eq!(BasicMaterial::Cover.grip(), 1.0);
}
