use super::super::kind::tests::{Bell, Bells, Half};
use super::*;
use crate::testbed::{Scene, SceneEdit};

const PULL: Bell = Bell::Pull { frames: 2 };

fn script(steps: &str) -> Script<Bells> {
    let scene = Scene::parse(&format!(r#"{{ "steps": [{steps}] }}"#)).expect("a valid scene");
    Script::new(scene.steps, 100)
}

/// Every frame until it is over, always settled.
fn play(steps: &str) -> Vec<ScriptFrame<Bells>> {
    let mut script = script(steps);
    let mut frames = Vec::new();
    while frames
        .last()
        .is_none_or(|frame: &ScriptFrame<Bells>| !frame.done)
    {
        frames.push(script.frame(true));
    }
    assert_eq!(script.frames() as usize, frames.len() - 1);
    assert_eq!(script.taken(), script.steps());
    frames
}

#[test]
fn a_walk_lasts_as_long_as_it_says() {
    let frames = play(r#"{ "walk": { "dir": [3, 4], "frames": 2, "run": true } }, "jump""#);
    assert_eq!(frames.len(), 4);
    for frame in &frames[..2] {
        assert!((frame.input.walk.x - 0.6).abs() < 1e-9 && (frame.input.walk.y - 0.8).abs() < 1e-9);
        assert!(frame.input.run && !frame.input.jump);
    }
    assert!(frames[2].input.jump && !frames[2].input.run);
    assert_eq!(frames[3].input, ScriptInput::default());
}

#[test]
fn a_walk_to_nowhere_stands_still() {
    let frames = play(r#"{ "walk": { "dir": [0, 0], "frames": 1 } }"#);
    assert_eq!(frames[0].input, ScriptInput::NONE);
}

#[test]
fn a_step_of_no_frames_is_skipped() {
    let steps = r#"{ "wait": { "frames": 0 } }, { "walk": { "dir": [1, 0], "frames": 0 } },
        { "pull": { "frames": 0 } }, { "shot": "a.png" }"#;
    let frames = play(steps);
    assert_eq!(frames.len(), 2);
    assert_eq!(frames[0].input, ScriptInput::NONE);
    assert!(frames[0].actions.is_empty());
}

#[test]
fn what_takes_no_time_goes_in_the_frame_of_what_does() {
    let steps = r#"{ "phase": "dark" }, { "teleport": [1, 2] }, { "edit": { "erase": { "at": [3, 4] } } },
        "ring", { "wait": { "frames": 1 } }, "ring""#;
    let frames = play(steps);
    assert_eq!(frames.len(), 2);
    assert_eq!(frames[0].phase, Some(Half::Dark));
    assert_eq!(frames[0].teleport, Some([1, 2]));
    assert_eq!(frames[0].edits, [SceneEdit::Erase { at: [3, 4] }]);
    assert_eq!(frames[0].actions, [Bell::Ring]);
    assert_eq!(frames[1].actions, [Bell::Ring], "the last frame counts too");
}

#[test]
fn settling_waits_for_the_world() {
    let mut script = script(r#""settle", { "shot": "a.png" }"#);
    assert!(script.frame(false).shots.is_empty());
    assert!(script.frame(false).shots.is_empty());
    assert_eq!(script.frame(true).shots, ["a.png"]);
}

#[test]
fn what_was_just_changed_is_not_settled_yet() {
    let changes = [
        r#"{ "phase": "dark" }"#,
        r#"{ "teleport": [1, 2] }"#,
        r#"{ "edit": { "erase": { "at": [3, 4] } } }"#,
        r#""ring""#,
    ];
    for change in changes {
        let mut script = script(&format!(r#"{change}, "settle", {{ "shot": "a.png" }}"#));
        assert!(script.frame(true).shots.is_empty(), "{change}");
        assert_eq!(script.frame(true).shots, ["a.png"], "{change}");
    }
}

#[test]
fn a_shot_shows_what_was_going_on() {
    let steps = r#"{ "pull": { "frames": 2 } }, { "shot": "a.png" }, { "shot": "b.png" },
        { "wait": { "frames": 1 } }, { "shot": "c.png" }"#;
    let frames = play(steps);
    let pulled: Vec<bool> = frames.iter().map(|frame| frame.actions == [PULL]).collect();
    assert_eq!(pulled, [true, true, true, true, false, false, false]);
}

#[test]
fn a_scene_that_never_ends_is_given_up() {
    let scene: Scene<Bells> = Scene::parse(r#"{ "steps": ["settle"] }"#).expect("a valid scene");
    let mut script = Script::new(scene.steps, 3);
    let frames: Vec<ScriptFrame<Bells>> = (0..4).map(|_| script.frame(false)).collect();
    assert!(!frames[2].done && frames[3].done);
    let note = frames[3].note.as_deref();
    assert_eq!(note, Some("it gave up at step 1 of 1, after 3 frames"));
    assert_eq!((script.taken(), script.frames()), (0, 3));
}
