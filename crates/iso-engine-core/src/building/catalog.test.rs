//! Tests for the list of what can be built.

use super::*;

const LIST: &str = r#"[
  { "id": "paths", "entries": [
    { "id": "road", "raises": "stone_path", "cost": [{ "item": "stone", "amount": 2 }] }
  ] },
  { "id": "homes", "needs": "forge", "entries": [
    { "id": "hut", "raises": "hut", "cost": [{ "item": "wood", "amount": 30 }] }
  ] }
]"#;

fn groups() -> Vec<BuildGroup<String>> {
    serde_json::from_str(LIST).unwrap()
}

#[test]
fn a_list_is_read_from_the_content_of_a_game() {
    let list = BuildCatalog::new(groups()).unwrap();
    assert_eq!(list.groups().len(), 2);
    let (group, entry) = list.entry("hut").unwrap();
    assert_eq!(group.needs.as_deref(), Some("forge"));
    assert_eq!(entry.cost, [ItemAmount::new("wood", 30)]);
    assert_eq!(list.entry("castle"), None);
}

#[test]
fn a_repeated_name_or_a_missing_price_is_an_error() {
    let mut twice = groups();
    twice[0].entries[0].id = "hut".to_owned();
    let error = BuildCatalog::new(twice).unwrap_err();
    assert_eq!(error.to_string(), "hut is listed twice");
    let mut free = groups();
    free[1].entries[0].cost[0].amount = 0;
    let error = BuildCatalog::new(free).unwrap_err();
    assert_eq!(error.to_string(), "hut has no price");
}

#[test]
fn a_share_of_a_cost_is_never_nothing() {
    let cost = [ItemAmount::new("wood", 10), ItemAmount::new("rope", 1)];
    let back = share_of(&cost, (3, 4));
    assert_eq!(
        back,
        [ItemAmount::new("wood", 7), ItemAmount::new("rope", 1)]
    );
}
