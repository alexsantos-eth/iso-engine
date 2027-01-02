//! Tests for what is carried apart from the slots.

use super::*;

fn belt() -> Belt {
    ["stone_axe", "copper_axe", "lantern", "stone_axe"]
        .into_iter()
        .collect()
}

#[test]
fn each_unit_is_kept_in_the_order_it_was_gained() {
    let mut belt = belt();
    belt.give("rope");
    assert_eq!(belt.carried().last().unwrap(), "rope");
    assert_eq!(belt.count("stone_axe"), 2);
    assert_eq!(belt.count("gold_axe"), 0);
    let owned = [
        ("stone_axe", 2),
        ("copper_axe", 1),
        ("lantern", 1),
        ("rope", 1),
    ];
    assert_eq!(belt.owned(), owned);
}

#[test]
fn taking_removes_one_unit() {
    let mut belt = belt();
    assert!(belt.take("stone_axe"));
    assert_eq!(belt.count("stone_axe"), 1);
    assert!(belt.take("stone_axe"));
    assert!(!belt.take("stone_axe"));
}

#[test]
fn the_best_is_the_one_worth_the_most_and_the_first_among_equals() {
    let tier = |id: &str| match id {
        "stone_axe" => Some(1),
        "copper_axe" | "iron_axe" => Some(2),
        _ => None,
    };
    let mut belt = belt();
    belt.give("iron_axe");
    assert_eq!(belt.best(tier), Some("copper_axe"));
    assert_eq!(belt.best(|_| None::<u8>), None);
    assert_eq!(Belt::default().best(tier), None);
}

#[test]
fn what_the_game_no_longer_has_is_left_out_and_told() {
    let saved = belt().carried().to_vec();
    let (belt, dropped) = Belt::restore(saved, |id| id != "lantern");
    assert_eq!(belt.carried(), ["stone_axe", "copper_axe", "stone_axe"]);
    assert_eq!(dropped, ["lantern"]);
}
