use super::super::kind::tests::{Bell, Bells};
use super::*;

fn parse(json: &str) -> Result<Scene, String> {
    Scene::parse(json)
}

fn error(json: &str) -> String {
    parse(json).expect_err(json)
}

#[test]
fn an_empty_scene_settles_and_takes_a_shot() {
    let scene = parse("{}").expect("a valid scene");
    assert_eq!(
        scene.steps,
        [Step::Settle, Step::Shot("scene.png".to_owned())]
    );
    assert_eq!((scene.out.as_str(), scene.max_frames), ("shots", 600));
    assert_eq!((scene.seed, scene.window, scene.zoom), (None, None, None));
    assert_eq!((scene.phase, scene.player), (None, None));
}

#[test]
fn a_scene_says_where_it_happens_and_what_happens() {
    let scene = parse(
        r#"{
            "seed": 7, "window": [640, 400], "zoom": 1.5, "phase": "dusk", "player": [3, 4],
            "out": "pictures", "maxFrames": 90,
            "edits": [{ "erase": { "at": [1, 1] } }],
            "steps": [
                { "walk": { "dir": [1, 0], "frames": 4, "run": true } }, "jump", { "wait": { "frames": 2 } }, "settle",
                { "teleport": [5, 6] }, { "phase": "dawn" }, { "edit": { "erase": { "at": [2, 2] } } }, { "shot": "a.png" }
            ]
        }"#,
    )
    .expect("a valid scene");
    assert_eq!((scene.seed, scene.window), (Some(7), Some([640, 400])));
    assert_eq!((scene.zoom, scene.player), (Some(1.5), Some([3, 4])));
    assert_eq!(scene.phase.as_deref(), Some("dusk"));
    assert_eq!((scene.out.as_str(), scene.max_frames), ("pictures", 90));
    assert_eq!(scene.edits.len(), 1);
    let times: Vec<bool> = scene.steps.iter().map(Step::takes_time).collect();
    assert_eq!(times, [true, true, true, false, false, false, false, true]);
    assert_eq!(scene.shots().collect::<Vec<_>>(), ["a.png"]);
}

#[test]
fn the_time_a_step_of_the_game_takes_is_its_own() {
    assert!(!Step::<Bells>::Act(Bell::Ring).takes_time());
    assert!(Step::<Bells>::Act(Bell::Pull { frames: 1 }).takes_time());
}

#[test]
fn what_is_misspelt_is_found() {
    let wrong = error(r#"{ "zooom": 2 }"#);
    assert!(
        wrong.contains("`zooom`") && wrong.contains("zoom,"),
        "{wrong}"
    );
    let wrong = error(r#"{ "steps": ["settle", "jmup"] }"#);
    assert!(wrong.starts_with("step 2: jmup: "), "{wrong}");
    assert!(wrong.contains("walk, jump"), "{wrong}");
    let wrong = error(r#"{ "steps": [{ "wait": { "frame": 2 } }] }"#);
    assert!(wrong.starts_with("step 1: wait: "), "{wrong}");
}

#[test]
fn a_scene_has_to_have_its_shape() {
    assert!(error("[]").contains("map"));
    assert!(error(r#"{ "steps": "settle" }"#).contains("a list"));
    for step in ["3", "{}", r#"{ "jump": null, "settle": null }"#] {
        let wrong = error(&format!(r#"{{ "steps": [{step}] }}"#));
        assert!(wrong.contains("its name alone"), "{wrong}");
    }
}

#[test]
fn what_cannot_be_played_is_refused() {
    assert!(error(r#"{ "maxFrames": 0 }"#).contains("maxFrames"));
    assert!(error(r#"{ "window": [0, 400] }"#).contains("window"));
    assert!(error(r#"{ "zoom": 0 }"#).contains("zoom"));
    assert!(error(r#"{ "steps": [{ "shot": "../a.png" }] }"#).contains("../a.png"));
}

#[test]
fn a_shot_stays_in_its_folder() {
    assert!(is_shot_name("a.png") && is_shot_name("the hill 2.png"));
    for name in ["", ".png", "a.jpg", "a/b.png", "a\\b.png", "...png"] {
        assert!(!is_shot_name(name), "{name}");
    }
}
