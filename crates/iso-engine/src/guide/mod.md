# Guide on the screen

Shows the player what to do over the game itself: a cursor that touches where they have to, or the keys they have to press,
with a note and a mark that points at where to go. What to teach and when comes from `Coach` and `GuideProgress`, which
the [guide of the core](https://github.com/alexsantos-eth/iso-engine/blob/main/crates/iso-engine-core/src/guide/mod.md)
explains. They are here too.

```rust,no_run
use iso_engine::guide::{
    Coach, Gesture, GuideStyle, HandConfig, KeyGesture, KeysConfig, Lesson, Stage,
};
use iso_engine::macroquad::prelude::{KeyCode, Rect, is_key_down, screen_height, screen_width};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Control {
    Walk,
    OpenBag,
}

impl Lesson for Control {
    const ALL: &'static [Self] = &[Self::Walk, Self::OpenBag];
}

/// Draws the lesson on the screen, after everything else.
fn draw_lesson(coach: &Coach<Control>, bag_button: Rect, has_touch: bool) {
    let Some((lesson, age_ms)) = coach.shown() else {
        return;
    };
    let size = (screen_width(), screen_height());
    let style = GuideStyle::DEFAULT;
    if has_touch {
        let gesture = match lesson {
            Control::Walk => Gesture::Drag { run: false },
            Control::OpenBag => Gesture::Tap(bag_button),
        };
        let stage = Stage { size, finger: None };
        if let Some(show) = HandConfig::DEFAULT.show(gesture, age_ms, stage) {
            style.draw_hands(&show);
        }
    } else {
        let gesture = match lesson {
            Control::Walk => KeyGesture::Walk([KeyCode::W, KeyCode::A, KeyCode::S, KeyCode::D]),
            Control::OpenBag => KeyGesture::Tap(KeyCode::I),
        };
        let foot = (size.0 / 2.0, size.1 - 90.0);
        let label = |key: KeyCode| format!("{key:?}");
        let show = KeysConfig::DEFAULT.show(gesture, age_ms, foot, label, is_key_down);
        style.draw_keys(&show);
    }
    style.draw_note("Walk over the hills", (size.0 / 2.0, size.1 - 24.0));
}
```

`cargo run --example guide` plays all the gestures.

## The hand

| `Gesture` | What it does |
| --- | --- |
| `Drag` | Takes the stick around, up to its rim to run |
| `Second` | Taps with another finger while the first one walks, once or twice, as for a jump |
| `Hold` | Stays on the glass |
| `Look` | Spreads two fingers and drags them |
| `Tap`, `Keep` | Presses a button, or holds it down. Give it the rectangle you draw the button in |

- Say in `Stage::finger` where the player has their finger on the stick. The hand steps aside from what they already do, and
  for a `Second` it goes to the free side of the screen.
- It comes from the side where it fits: from the right or the left, and from above for what is at the foot of the screen.
- `HandConfig::touch` should be the configuration of your stick, so that both have the same size.

## The keys

`KeyGesture` is made of the actions of your game, and `label` says what the player has on each, so the keys shown are always
theirs; with [`Bindings`](crate::input) it is what the settings print. They play by themselves until the player presses one,
and then they follow the player. Do not teach a gesture whose `has_keys` is false.

## Looks

`GuideStyle` is plain: it shows each hand as a cursor, with its point where the finger touches. With art of your own, draw what `HandShow` and `KeysShow` say, which are only places and states.
`HandSheet` is for a hand drawn as the cells of a sheet, and gives the cell, the place and the turn of each.

## A mark on the world

`edge_point` keeps a mark over its target, or at the edge of the screen on the way there when the target is out of it:

```rust
use iso_engine::guide::edge_point;
use iso_engine::macroquad::math::Rect;

let room = Rect::new(40.0, 40.0, 320.0, 520.0);
assert_eq!(edge_point(room, (200.0, 100.0)), (200.0, 100.0));
assert_eq!(edge_point(room, (1000.0, 300.0)), (360.0, 300.0));
```

Leave out of `room` what the mark should not cover, such as the note at the foot.

## Configuration

`HandConfig`, `KeysConfig` and `GuideStyle`. The lengths of a gesture stretch it as a whole.
