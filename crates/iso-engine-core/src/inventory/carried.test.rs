//! Tests for the part of a save with what the player carries.

use super::*;
use crate::world::{saved_seed, seed_systems};

const FORMAT: CarriedFormat = CarriedFormat::DEFAULT;

fn stacks(item: &str) -> Option<u32> {
    matches!(item, "wood" | "stone").then_some(50)
}

fn is_tool(id: &str) -> bool {
    id.ends_with("_axe")
}

fn carried() -> Carried {
    let mut inventory = Inventory::new(4);
    inventory.add("wood", 7, &stacks);
    inventory.add("stone", 2, &stacks);
    Carried {
        inventory,
        belt: ["stone_axe", "copper_axe"].into_iter().collect(),
    }
}

#[test]
fn what_is_written_reads_back_the_same() {
    let written = FORMAT.write(json!({}), &carried());
    let restored = FORMAT.read(&written, 4, &stacks, is_tool).unwrap();
    assert_eq!(restored.carried, carried());
    assert!(restored.dropped.is_empty());
}

#[test]
fn the_part_sits_beside_the_others() {
    let written = FORMAT.write(seed_systems(9), &carried());
    assert_eq!(saved_seed(&written), Some(9));
    assert_eq!(written["inventory"]["version"], 1);
    let over_nothing = CarriedFormat::default().write(Value::Null, &carried());
    assert_eq!(over_nothing["inventory"], written["inventory"]);
}

#[test]
fn a_game_can_keep_it_under_a_name_and_version_of_its_own() {
    let format = CarriedFormat {
        part: "backpack",
        version: 3,
    };
    let written = format.write(json!({}), &carried());
    assert_eq!(written["backpack"]["version"], 3);
    assert!(format.read(&written, 4, &stacks, is_tool).is_some());
    assert_eq!(FORMAT.read(&written, 4, &stacks, is_tool), None);
}

#[test]
fn another_version_or_something_else_is_not_read() {
    let mut written = FORMAT.write(json!({}), &carried());
    written["inventory"]["version"] = 99.into();
    assert_eq!(FORMAT.read(&written, 4, &stacks, is_tool), None);
    let odd = json!({ "inventory": "a lot" });
    assert_eq!(FORMAT.read(&odd, 4, &stacks, is_tool), None);
}

#[test]
fn what_the_game_no_longer_has_is_left_out_and_told() {
    let mut written = FORMAT.write(json!({}), &carried());
    written["inventory"]["slots"][0]["item"] = "gold".into();
    written["inventory"]["tools"][0] = "laser".into();
    let restored = FORMAT.read(&written, 4, &stacks, is_tool).unwrap();
    assert_eq!(restored.dropped, ["gold", "laser"]);
    assert_eq!(restored.carried.inventory.count("wood"), 0);
    assert_eq!(restored.carried.belt.carried(), ["copper_axe"]);
}
