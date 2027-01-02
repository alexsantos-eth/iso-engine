use super::*;

fn argument(arguments: &[&str]) -> Option<PathBuf> {
    scene_argument(arguments.iter().map(ToString::to_string))
}

#[test]
fn a_game_is_told_which_scene_to_play() {
    let hill = Some(PathBuf::from("hill.json"));
    assert_eq!(argument(&["game", "--scene", "hill.json"]), hill);
    assert_eq!(argument(&["game", "-v", "--scene=hill.json"]), hill);
    assert_eq!(argument(&["game", "--scenery=hill.json"]), None);
    assert_eq!(argument(&["game", "--scene"]), None);
    assert_eq!(argument(&["game"]), None);
}

#[test]
fn what_a_scene_makes_goes_next_to_it() {
    let out = out_dir(Path::new("scenes/hill.json"), "shots");
    assert_eq!(out, Path::new("scenes/shots"));
    assert_eq!(out_dir(Path::new("hill.json"), "shots"), Path::new("shots"));
    assert_eq!(
        out_dir(Path::new("a/b.json"), "/tmp/c"),
        Path::new("/tmp/c")
    );
    assert_eq!(shot_path(&out, "a.png"), Some(out.join("a.png")));
    assert_eq!(shot_path(&out, "../a.png"), None);
}

#[test]
fn a_run_keeps_what_happened() {
    let scene: Scene = Scene::parse(r#"{ "maxFrames": 1 }"#).expect("a valid scene");
    let mut run = SceneRun::new(&scene);
    assert!(!run.frame(false).done);
    run.kept("a.png");
    run.note("the hill is gone");
    run.check(Ok(()));
    run.check(Err("so is the lamp".to_owned()));
    assert!(run.frame(false).done);
    let report = run.report();
    assert_eq!((report.frames, report.steps_taken, report.steps), (1, 0, 2));
    assert_eq!(report.shots, ["a.png"]);
    assert_eq!(report.notes[..2], ["the hill is gone", "so is the lamp"]);
    assert!(report.notes[2].contains("gave up"));
}
