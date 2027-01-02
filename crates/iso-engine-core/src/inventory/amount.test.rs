//! Tests for amounts of items and for who says how many fit in a slot.

use super::*;

#[test]
fn an_amount_is_read_from_the_content_of_a_game() {
    let read: ItemAmount = serde_json::from_str(r#"{ "item": "wood", "amount": 3 }"#).unwrap();
    assert_eq!(read, ItemAmount::new("wood", 3));
}

#[test]
fn a_misspelled_field_is_an_error_instead_of_nothing() {
    let read = serde_json::from_str::<ItemAmount>(r#"{ "item": "wood", "amount": 3, "cuont": 1 }"#);
    assert!(read.is_err());
}

#[test]
fn a_closure_says_how_many_fit() {
    let limits = |item: &str| (item == "wood").then_some(50);
    assert_eq!(limits.stack_of("wood"), Some(50));
    assert_eq!(limits.stack_of("gold"), None);
}
