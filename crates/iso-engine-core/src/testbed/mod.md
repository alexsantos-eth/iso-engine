# Testbed

Play a game from a file, with no one at the keyboard. The file is a *scene*: where the world opens, what is changed in it
and what happens, step by step. What comes back is pictures and a report. Use it to see a change working, to take the
pictures of a pull request, or to let a script or an agent look at the game.

Here is what a scene says and how its steps turn into frames. With `iso-engine`, `Engine::run_scene` plays it.

```json
{
  "player": [7, 0],
  "phase": "evening",
  "edits": [{ "raise": { "at": [9, 0], "times": 2 } }],
  "steps": [
    "settle",
    { "shot": "before.png" },
    { "walk": { "dir": [1, 0], "frames": 20 } },
    { "shot": "after.png" }
  ]
}
```

## The fields

All are optional.

| Field | What it says |
| --- | --- |
| `seed` | The seed of the world. The game reads it when it makes the world |
| `window` | The size of the window in pixels, `[width, height]`. The game reads it when it opens the window |
| `zoom` | The zoom of the camera, past its limits if need be |
| `phase` | The moment of the day it starts and stays at |
| `player` | The cell the player starts on |
| `edits` | Changes made before the first step |
| `steps` | What happens, in order. Without them, it settles and takes one shot, `scene.png` |
| `out` | The folder for its shots and its report, from that of the scene: `shots` |
| `maxFrames` | The frames after which it gives up: 600 |

## The steps

| Step | What it does | Frames |
| --- | --- | --- |
| `{ "walk": { "dir": [1, 0], "frames": 20, "run": true } }` | Walks along the axes of the world | `frames` |
| `"jump"` | Presses jump | 1 |
| `{ "wait": { "frames": 10 } }` | Lets time go by | `frames` |
| `"settle"` | Waits until the world is made and its light is still | As many as it takes |
| `{ "teleport": [7, 0] }` | Puts the player on a cell | None |
| `{ "phase": "noon" }` | Goes to a moment of the day, and stays | None |
| `{ "edit": … }` | Changes the world | None |
| `{ "shot": "a.png" }` | Keeps the frame | 1 |

What takes no frames happens in the frame of the next step that does. Put a `settle` before a shot: shadows take some frames
to come after a change.

## The edits

`raise` and `lower` take `at` and, if it is more than one block, `times`. `surface` takes `at` and a `material`. `place` takes
`at` and a `blueprint`, the name a save of the game gives to what it is. `erase` takes `at`.

## What your game adds

A [`SceneKind`](crate::testbed::SceneKind) names your own steps, fields, edits and moments of the day. They are read with serde, so a name that
is not there is an error that says which ones are:

```rust
use iso_engine_core::testbed::{NoExtras, Scene, SceneAction, SceneEdit, SceneKind, Step};
use serde::Deserialize;

#[derive(Clone, Debug, PartialEq)]
struct Farm;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Chore {
    Sow,
    Water { frames: u32 },
}

impl SceneAction for Chore {
    fn frames(&self) -> Option<u32> {
        match self {
            Chore::Sow => None,
            Chore::Water { frames } => Some(*frames),
        }
    }
}

impl SceneKind for Farm {
    type Extras = NoExtras;
    type Action = Chore;
    type Edit = SceneEdit;
    type Phase = String;
}

let scene = Scene::<Farm>::parse(r#"{ "steps": ["sow", { "water": { "frames": 8 } }] }"#)?;
assert_eq!(scene.steps[0], Step::Act(Chore::Sow));
assert!(Scene::<Farm>::parse(r#"{ "steps": ["saw"] }"#).is_err());
# Ok::<(), String>(())
```

An action that `lasts_through_shots` is given again in the frame of a shot right after it, to picture it halfway.

## In a loop of your own

[`SceneRun`](crate::testbed::SceneRun) gives one [`ScriptFrame`](crate::testbed::ScriptFrame) after another. Do what it says, draw, keep its shots, and tell it in the next call
whether the world has settled:

```rust
use iso_engine_core::testbed::{Scene, SceneRun};

let scene: Scene = Scene::parse(r#"{ "steps": ["jump", { "shot": "jump.png" }] }"#)?;
let mut run = SceneRun::new(&scene);
loop {
    let frame = run.frame(true);
    if frame.done {
        break;
    }
    // Here: change the world, move the player with `frame.input` and draw.
    for shot in frame.shots {
        run.kept(shot);
    }
}
assert_eq!(run.report().summary(), "scene: 2 of 2 steps in 2 frames, 1 shot(s), 0 note(s)");
# Ok::<(), String>(())
```

Make every frame last the same, and not what the clock says, so that a slow machine plays the scene as a fast one.

## Configuration

`DEFAULT_OUT` and `DEFAULT_MAX_FRAMES` are what `out` and `maxFrames` say when a scene does not.
