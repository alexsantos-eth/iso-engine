use super::super::step::tests::{Beast, ground_from};
use super::*;
use crate::terrain::TerrainMaterial;

const HOME: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };
const RULE: BirthRule = BirthRule {
    chance: 0.5,
    per_chunk: 5,
    id_bits: 1 << 50,
    ..BirthRule::DEFAULT
};

fn rows(ch: &str) -> Vec<String> {
    vec![ch.repeat(32); 32]
}

fn born(rule: BirthRule, seed: u64, rows: &[String]) -> Vec<Creature<Beast>> {
    let rows: Vec<&str> = rows.iter().map(String::as_str).collect();
    rule.births(seed, HOME, &ground_from(&rows), Beast::Crab, |_, column| {
        column.surface == TerrainMaterial::Sand
    })
}

#[test]
fn they_are_born_where_it_suits_them_and_no_more_than_the_most() {
    let crabs = born(RULE, 7, &rows("."));
    assert_eq!(crabs.len(), RULE.per_chunk);
    assert!(crabs.iter().all(|crab| crab.id & RULE.id_bits != 0));
    assert!(born(RULE, 7, &rows("0")).is_empty(), "grass is no beach");
    assert!(born(RULE, 7, &rows("~")).is_empty());
    assert!(born(RULE, 7, &[]).is_empty());
}

#[test]
fn no_two_share_a_home() {
    let eager = BirthRule {
        chance: 1.0,
        tries: 400,
        per_chunk: 400,
        ..RULE
    };
    let crabs = born(eager, 7, &rows("."));
    let homes: std::collections::HashSet<WorldCoord> = crabs.iter().map(|c| c.home).collect();
    assert_eq!(homes.len(), crabs.len());
}

#[test]
fn the_seed_and_the_label_choose_the_homes() {
    let homes = |rule, seed| -> Vec<WorldCoord> {
        let crabs = born(rule, seed, &rows("."));
        crabs.iter().map(|crab| crab.home).collect()
    };
    assert_eq!(homes(RULE, 7), homes(RULE, 7));
    assert_ne!(homes(RULE, 7), homes(RULE, 8));
    let other = BirthRule {
        label: "others",
        ..RULE
    };
    assert_ne!(homes(RULE, 7), homes(other, 7));
}

#[test]
fn homes_fall_inside_chunks_of_any_size() {
    let small = BirthRule {
        grid: ChunkGrid::new(4).expect("a chunk of 4 columns"),
        chance: 1.0,
        ..BirthRule::default()
    };
    let crabs = born(small, 7, &rows("."));
    assert!(!crabs.is_empty());
    assert!(crabs.iter().all(|crab| crab.home.x < 4 && crab.home.y < 4));
}

#[test]
fn cover_counts_the_tall_things_around() {
    let ground = ground_from(&["T00T", "0000", "0000", "T00T"]);
    let home = WorldCoord { x: 1, y: 1 };
    assert!(Cover::default().stands_around(&ground, home));
    let more = Cover {
        cells: 5,
        ..Cover::DEFAULT
    };
    assert!(!more.stands_around(&ground, home));
    let near = Cover {
        reach: 1,
        ..Cover::DEFAULT
    };
    assert!(!near.stands_around(&ground, home));
    let taller = Cover {
        height: 3.0,
        ..Cover::DEFAULT
    };
    assert!(!taller.stands_around(&ground, home));
    let none = Cover {
        cells: 0,
        ..Cover::DEFAULT
    };
    assert!(none.stands_around(&ground_from(&[]), home));
}
