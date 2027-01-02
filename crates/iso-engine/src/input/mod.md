# Input

The keyboard, the mouse and the fingers, turned into what the player wants.

## Actions, not keys

A game asks for actions, and `Bindings` knows the keys of each. List yours once:

```rust
use iso_engine::input::{Action, Bindings, Button, Slots};
use iso_engine::macroquad::prelude::KeyCode;

#[derive(Clone, Copy, PartialEq)]
enum Do {
    Jump,
    OpenMap,
    Back,
}

impl Action for Do {
    const LISTED: &'static [Self] = &[Self::Jump, Self::OpenMap];

    fn id(self) -> Option<&'static str> {
        match self {
            Self::Jump => Some("jump"),
            Self::OpenMap => Some("map"),
            Self::Back => None,
        }
    }

    fn defaults(self) -> Slots {
        let key = match self {
            Self::Jump => KeyCode::Space,
            Self::OpenMap => KeyCode::M,
            Self::Back => KeyCode::Escape,
        };
        [Some(Button::Key(key)), None]
    }
}

let mut bindings = Bindings::<Do>::default();
bindings.bind(Do::Jump, 0, Button::Key(KeyCode::M));
assert_eq!(bindings.buttons(Do::OpenMap)[0], Some(Button::Key(KeyCode::Space)), "they swap");

let saved = bindings.to_json();
assert!(Bindings::<Do>::from_json(&saved).is_some_and(|read| read == bindings));
```

In the loop, ask `bindings.pressed(Do::Jump)`, `bindings.down(…)` or, to walk, `bindings.directions([up, down, left, right])`.

- Each action has two buttons. A key is never in two actions of the list: whoever had it takes the one that leaves.
- An action out of `LISTED`, like `Back`, cannot be changed. If the player gives its key to another, it goes without it
  until the key is free again.
- `from_json` returns `None` for a text that makes no sense. An action the text does not have opens with its default keys,
  so a new version of your game can add actions.
- `shortcut(KeyCode::S)` is Ctrl+S, unless the player uses Ctrl for something else.

For a settings screen, `button_of` says whether a key can be chosen and `Button::label` what to write on it.
`Button::label_with` takes your translation of keys such as `page_up`. Out of the box, Escape and Backspace
cannot be chosen: they are there to cancel and to clear.

`Button` may get other devices in the future, such as gamepads, without changing how a game asks.

## Fingers

`read_touches` gives the fingers to [`TouchControls`](iso_engine_core::touch), which turns them into a walk, taps and
camera gestures. `StickStyle` draws a plain stick; `TouchControls::view` has all you need to draw your own.
`mouse_as_touch` makes a finger of the mouse, to try it on a computer, and `screen_rect` turns the area of a button into one
for `set_blocks`.

```rust,no_run
use iso_engine::input::{StickStyle, mouse_as_touch, read_touches};
use iso_engine::macroquad::prelude::*;
use iso_engine::touch::TouchControls;

fn frame(controls: &mut TouchControls) {
    let mut touches = read_touches();
    touches.extend(mouse_as_touch());
    let (width, height) = (screen_width(), screen_height());
    let asked = controls.update(width, height, &touches, get_time() * 1000.0);
    // … move with `asked.walk`, and then, over the world:
    StickStyle::DEFAULT.draw(&controls.view(width, height));
}
```

## Looking around

`PointerLook` reads the drag and the wheel of the mouse, and two fingers, into what a
[`CameraLook`](iso_engine_core::camera::CameraLook) needs.

## Configuration

| Config | Sets |
| --- | --- |
| `Action::KEYS` | The keys a player can choose; `BINDABLE_KEYS` by default |
| `StickStyle` | Colours of the plain stick |
| `PointerConfig` | Which buttons drag the view and how much the wheel brings it closer |
