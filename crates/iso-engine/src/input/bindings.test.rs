use super::*;
use crate::gpu::{GpuSuite, check};

/// What a small game asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Do {
    MoveUp,
    Jump,
    Gather,
    Map,
    Clock,
    Pick(u8),
    Back,
}

impl Action for Do {
    const LISTED: &'static [Self] = &[
        Self::MoveUp,
        Self::Jump,
        Self::Gather,
        Self::Map,
        Self::Clock,
    ];

    fn id(self) -> Option<&'static str> {
        Some(match self {
            Self::MoveUp => "move_up",
            Self::Jump => "jump",
            Self::Gather => "gather",
            Self::Map => "map",
            Self::Clock => "clock",
            Self::Pick(_) | Self::Back => return None,
        })
    }

    fn defaults(self) -> Slots {
        let [main, other] = match self {
            Self::MoveUp => [Some(KeyCode::W), Some(KeyCode::Up)],
            Self::Jump => [Some(KeyCode::Space), None],
            Self::Gather => [Some(KeyCode::E), None],
            Self::Map => [Some(KeyCode::M), None],
            Self::Clock => [Some(KeyCode::C), None],
            Self::Pick(0) => [Some(KeyCode::Key1), None],
            Self::Pick(_) => [None, None],
            Self::Back => [Some(KeyCode::Escape), None],
        };
        [main.map(Button::Key), other.map(Button::Key)]
    }
}

/// The button of a key.
const fn key(code: KeyCode) -> Button {
    Button::Key(code)
}

#[test]
fn a_game_opens_with_the_keys_it_chose() {
    let bindings = Bindings::<Do>::default();
    let asks = |action, code| bindings.any(action, |button| button == key(code));
    assert!(asks(Do::MoveUp, KeyCode::W) && asks(Do::MoveUp, KeyCode::Up));
    assert!(asks(Do::Jump, KeyCode::Space));
    assert!(asks(Do::Back, KeyCode::Escape));
    assert!(!asks(Do::Gather, KeyCode::Space));
}

#[test]
fn a_free_key_replaces_the_one_that_was_there() {
    let mut bindings = Bindings::<Do>::default();
    bindings.bind(Do::Gather, 0, key(KeyCode::F));
    assert_eq!(bindings.buttons(Do::Gather), [Some(key(KeyCode::F)), None]);
    assert!(!bindings.holds(key(KeyCode::E)));
}

#[test]
fn a_key_that_was_taken_is_swapped() {
    let mut bindings = Bindings::<Do>::default();
    bindings.bind(Do::Gather, 0, key(KeyCode::M));
    assert_eq!(bindings.buttons(Do::Gather)[0], Some(key(KeyCode::M)));
    assert_eq!(bindings.buttons(Do::Map)[0], Some(key(KeyCode::E)));
    bindings.bind(Do::MoveUp, 0, key(KeyCode::Up));
    assert_eq!(
        bindings.buttons(Do::MoveUp),
        [Some(key(KeyCode::Up)), Some(key(KeyCode::W))]
    );
    let same = bindings.clone();
    bindings.bind(Do::MoveUp, 0, key(KeyCode::Up));
    assert_eq!(bindings, same);
}

#[test]
fn a_fixed_action_gives_way_to_a_listed_one() {
    let mut bindings = Bindings::<Do>::default();
    assert_eq!(bindings.buttons(Do::Pick(0))[0], Some(key(KeyCode::Key1)));
    bindings.bind(Do::Jump, 1, key(KeyCode::Key1));
    assert_eq!(bindings.buttons(Do::Pick(0)), [None, None]);
    bindings.clear(Do::Jump, 1);
    assert_eq!(bindings.buttons(Do::Pick(0))[0], Some(key(KeyCode::Key1)));
    let same = bindings.clone();
    bindings.bind(Do::Back, 0, key(KeyCode::Q));
    bindings.clear(Do::Back, 0);
    assert_eq!(bindings, same);
}

#[test]
fn what_is_saved_is_read_back() {
    let mut bindings = Bindings::<Do>::default();
    bindings.bind(Do::Jump, 1, key(KeyCode::Kp0));
    bindings.clear(Do::MoveUp, 1);
    assert_eq!(
        Bindings::<Do>::from_json(&bindings.to_json()),
        Some(bindings)
    );
}

#[test]
fn a_file_that_makes_no_sense_is_left_alone() {
    assert_eq!(Bindings::<Do>::from_json("nonsense"), None);
    assert_eq!(Bindings::<Do>::from_json(r#"{"schemaVersion":9}"#), None);
}

#[test]
fn what_a_file_lacks_opens_by_default_without_repeating_a_key() {
    let text = r#"{"schemaVersion":1,"keyboard":{
        "jump":["M","Nonsense"],"gather":["M","F"],"unknown":["Q",null]}}"#;
    let bindings = Bindings::<Do>::from_json(text).expect("it is read");
    assert_eq!(bindings.buttons(Do::Jump), [Some(key(KeyCode::M)), None]);
    assert_eq!(bindings.buttons(Do::Gather), [None, Some(key(KeyCode::F))]);
    assert_eq!(bindings.buttons(Do::Map), [None, None]);
    assert_eq!(bindings.buttons(Do::Clock)[0], Some(key(KeyCode::C)));
}

#[test]
fn control_is_for_shortcuts_only_while_it_does_nothing_else() {
    let left = key(KeyCode::LeftControl);
    let mut bindings = Bindings::<Do>::default();
    assert!(bindings.control(|button| button == left));
    bindings.bind(Do::Jump, 0, left);
    assert!(!bindings.control(|button| button == left));
    assert!(bindings.control(|button| button == key(KeyCode::RightControl)));
}

#[test]
fn a_game_says_which_keys_can_be_chosen() {
    /// An action that only takes two keys.
    #[derive(Clone, Copy, PartialEq)]
    struct Fire;
    impl Action for Fire {
        const LISTED: &'static [Self] = &[Self];
        const KEYS: &'static [KeyCode] = &[KeyCode::Z, KeyCode::Escape];
        fn id(self) -> Option<&'static str> {
            Some("fire")
        }
        fn defaults(self) -> Slots {
            [Some(key(KeyCode::Z)), None]
        }
    }
    let of = Bindings::<Fire>::button_of;
    assert_eq!(of(KeyCode::Escape), Some(key(KeyCode::Escape)));
    assert_eq!(of(KeyCode::X), None);
    assert_eq!(Bindings::<Do>::button_of(KeyCode::Escape), None);
    assert!(Bindings::<Do>::button_of(KeyCode::X).is_some());
    let saved = r#"{"schemaVersion":1,"keyboard":{"fire":["X","Escape"]}}"#;
    let read = Bindings::<Fire>::from_json(saved).expect("it is read");
    assert_eq!(read.buttons(Fire), [None, Some(key(KeyCode::Escape))]);
}

async fn nobody_asks_for_anything_in_an_empty_window() {
    let bindings = Bindings::<Do>::default();
    assert!(!bindings.down(Do::Jump) && !bindings.pressed(Do::Jump));
    assert!(!bindings.shortcut(KeyCode::S));
    let walk = bindings.directions([Do::MoveUp, Do::Map, Do::Clock, Do::Gather]);
    assert!(!walk.up && !walk.down && !walk.left && !walk.right);
}

#[test]
fn the_keyboard_is_read() {
    GpuSuite::DEFAULT.run(
        "input::bindings::tests::the_keyboard_is_read",
        &[("nobody asks for anything in an empty window", || {
            check(nobody_asks_for_anything_in_an_empty_window())
        })],
    );
}
