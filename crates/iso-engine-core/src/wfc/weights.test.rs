use super::*;
use crate::footprint::Footprint;
use crate::grid::WorldCoord;
use crate::terrain::TerrainMaterial;
use crate::wfc::SimpleBlueprint;

fn kind(id: &str) -> SimpleBlueprint {
    SimpleBlueprint {
        id: id.to_owned(),
        footprint: Footprint::default(),
        surfaces: vec![TerrainMaterial::Grass],
    }
}

fn row(length: i32) -> Vec<TerrainColumn> {
    (0..length)
        .map(|x| TerrainColumn {
            coord: WorldCoord { x, y: 0 },
            elevation: 0,
            surface: TerrainMaterial::Grass,
            walkable: true,
        })
        .collect()
}

#[test]
fn places_multiply_the_base_weight() {
    let rules = WfcRules::new(10.0, [("bush", 2.0), ("rock", 3.0)]);
    let kinds = [kind("bush"), kind("rock"), kind("unlisted")];
    let mut weights = Weights::of(&row(2), &kinds, &rules, 1, &WfcConfig::DEFAULT);
    assert_eq!([weights.at(0, 0), weights.at(1, 1)], [2.0, 3.0]);
    assert_eq!(weights.base(2), 0.0);
    weights.scale(2, |cell, kind| (cell * 10 + kind) as f64);
    assert_eq!([weights.at(0, 1), weights.at(1, 0)], [3.0, 20.0]);
    assert_eq!(weights.base(0), 2.0);
}

#[test]
fn a_cluster_swings_the_weight_of_its_members_together() {
    let mut rules = WfcRules::new(10.0, [("bush", 1.0), ("fern", 1.0), ("rock", 1.0)]);
    let clump = ClusterRule {
        members: vec!["bush".to_owned(), "fern".to_owned()],
        scale: 5.0,
        threshold: 0.5,
        inside: 4.0,
        outside: 0.25,
    };
    rules.clusters.insert("green".to_owned(), clump);
    let kinds = [kind("bush"), kind("fern"), kind("rock")];
    let weights = Weights::of(&row(60), &kinds, &rules, 1, &WfcConfig::DEFAULT);
    assert!((0..60).all(|cell| weights.at(cell, 0) == weights.at(cell, 1)));
    assert!((0..60).all(|cell| weights.at(cell, 2) == 1.0));
    assert!((0..60).any(|cell| weights.at(cell, 0) == 4.0));
    assert!((0..60).any(|cell| weights.at(cell, 0) == 0.25));
}
