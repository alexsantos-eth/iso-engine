use std::collections::HashSet;

use super::*;

#[test]
fn every_key_is_read_back_from_its_id() {
    for key in BINDABLE_KEYS {
        let button = Button::Key(key);
        assert_eq!(Button::from_id(&button.id(), &BINDABLE_KEYS), Some(button));
    }
    assert_eq!(Button::from_id("Nonsense", &BINDABLE_KEYS), None);
    assert_eq!(Button::from_id("Escape", &BINDABLE_KEYS), None);
    assert_eq!(Button::from_id("A", &[KeyCode::B]), None);
}

#[test]
fn every_key_has_a_label_of_its_own() {
    let labels: HashSet<String> = BINDABLE_KEYS.map(|key| Button::Key(key).label()).into();
    assert_eq!(labels.len(), BINDABLE_KEYS.len());
}

#[test]
fn letters_and_numbers_read_as_they_are_printed() {
    let labels = [
        (KeyCode::E, "E"),
        (KeyCode::Key4, "4"),
        (KeyCode::Kp4, "Num 4"),
        (KeyCode::KpAdd, "Num +"),
        (KeyCode::F5, "F5"),
        (KeyCode::Backslash, "\\"),
        (KeyCode::Space, "Space"),
        (KeyCode::PageUp, "Page up"),
    ];
    for (key, label) in labels {
        assert_eq!(Button::Key(key).label(), label);
    }
}

#[test]
fn only_words_are_translated() {
    let shout = |word: &str| format!("<{word}>");
    assert_eq!(
        Button::Key(KeyCode::KpEnter).label_with(shout),
        "<pad_enter>"
    );
    assert_eq!(Button::Key(KeyCode::Q).label_with(shout), "Q");
}
