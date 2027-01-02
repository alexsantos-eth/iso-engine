//! Tests for the keys that show what to press.

use super::*;

const KEYS: KeysConfig = KeysConfig::DEFAULT;
const SCREEN: (f32, f32) = (1200.0, 760.0);
const FOOT: (f32, f32) = (600.0, 660.0);
const WALK: [&str; 4] = ["W", "A", "S", "D"];
const GESTURES: [KeyGesture<&str>; 6] = [
    KeyGesture::Tap("E"),
    KeyGesture::Twice("Space"),
    KeyGesture::Hold("E"),
    KeyGesture::Walk(WALK),
    KeyGesture::Run {
        walk: WALK,
        run: "Shift",
    },
    KeyGesture::Look,
];

/// What is shown of `gesture` at `ms` to who presses nothing.
fn shown(gesture: KeyGesture<&str>, ms: f64) -> KeysShow {
    KEYS.show(gesture, ms, FOOT, str::to_owned, |_| false)
}

#[test]
fn every_gesture_plays_inside_the_screen() {
    for gesture in GESTURES {
        let shows: Vec<KeysShow> = (0..80)
            .map(|n| shown(gesture, f64::from(n) * 50.0))
            .collect();
        let down = |show: &KeysShow| {
            show.caps.iter().any(|cap| cap.pressed)
                || show.mouse.is_some_and(|(_, face)| face != MouseFace::Rest)
        };
        assert!(shows.iter().any(down), "{gesture:?}");
        assert!(!shows.iter().all(down), "{gesture:?}");
        for cap in shows.iter().flat_map(|show| &show.caps) {
            assert!(cap.rect.x >= 0.0 && cap.rect.right() <= SCREEN.0);
            assert!(cap.rect.y >= 0.0 && cap.rect.bottom() <= SCREEN.1);
        }
    }
}

#[test]
fn no_key_covers_another() {
    for gesture in GESTURES {
        let caps = shown(gesture, 0.0).caps;
        for (n, cap) in caps.iter().enumerate() {
            let others = &mut caps[..n].iter();
            assert!(others.all(|other| !other.rect.overlaps(&cap.rect)));
        }
    }
    assert_eq!(shown(GESTURES[4], 0.0).caps.len(), 5);
}

#[test]
fn running_holds_two_keys_and_twice_is_two_presses() {
    let run = shown(GESTURES[4], 1000.0);
    let down = run.caps.iter().filter(|cap| cap.pressed);
    let labels: Vec<&str> = down.map(|cap| cap.label.as_str()).collect();
    assert_eq!(labels, ["D", "Shift"]);
    let presses = |gesture| {
        let downs: Vec<bool> = (0..172)
            .map(|n| shown(gesture, f64::from(n) * 10.0).caps[0].pressed)
            .collect();
        downs.windows(2).filter(|two| !two[0] && two[1]).count()
    };
    assert_eq!(presses(KeyGesture::Twice("E")), 2);
    assert_eq!(presses(KeyGesture::Hold("E")), 1);
}

#[test]
fn the_keys_follow_the_player_once_they_press_one() {
    let show = KEYS.show(GESTURES[3], 100.0, FOOT, str::to_owned, |key| key == "D");
    let pressed: Vec<bool> = show.caps.iter().map(|cap| cap.pressed).collect();
    assert_eq!(pressed, [false, false, false, true]);
}

#[test]
fn a_long_word_takes_a_wider_key_up_to_a_limit() {
    assert_eq!(KEYS.wide("E"), KEYS.side);
    assert!(KEYS.wide("Space") > KEYS.side);
    assert_eq!(KEYS.wide("a word that never ends"), KEYS.widest);
}

#[test]
fn what_has_no_key_cannot_be_shown() {
    let none = |_: &str| String::new();
    assert!(GESTURES.iter().all(|one| one.has_keys(str::to_owned)));
    assert!(!GESTURES[0].has_keys(none) && !GESTURES[3].has_keys(none));
    assert!(GESTURES[5].has_keys(none), "the mouse is always there");
    let one_lacks = |key: &str| {
        if key == "Shift" {
            String::new()
        } else {
            key.to_owned()
        }
    };
    assert!(GESTURES[3].has_keys(one_lacks) && !GESTURES[4].has_keys(one_lacks));
}
