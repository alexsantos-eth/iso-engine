use super::*;

#[test]
fn outside_a_browser_nobody_has_to_tap() {
    assert!(can_sound());
    ask_for_tap();
    assert!(tap_arrived());
}
