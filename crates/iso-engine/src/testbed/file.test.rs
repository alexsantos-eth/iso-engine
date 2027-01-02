use super::*;

/// A folder of its own for a test.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("iso-engine-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).expect("a folder");
    folder
}

#[test]
fn a_scene_is_read_from_its_file() {
    let folder = folder("scene-read");
    let path = folder.join("hill.json");
    fs::write(&path, r#"{ "zoom": 2, "out": "pictures" }"#).expect("it is written");
    let file: SceneFile = SceneFile::read(&path).expect("a valid scene");
    assert_eq!(file.scene.zoom, Some(2.0));
    assert_eq!(file.out(), folder.join("pictures"));
    assert_eq!(file, SceneFile::new(&path, file.scene.clone()));

    fs::write(&path, r#"{ "zoom": -2 }"#).expect("it is written");
    let error = SceneFile::<PlainScene>::read(&path).expect_err("no such zoom");
    assert!(error.contains("hill.json: zoom"), "{error}");
    let missing = SceneFile::<PlainScene>::read(&folder.join("none.json"));
    assert!(missing.expect_err("no file").contains("none.json"));
    let _ = fs::remove_dir_all(folder);
}

#[test]
fn a_game_started_as_usual_has_no_scene() {
    assert_eq!(SceneFile::<PlainScene>::from_args(), Ok(None));
}

#[test]
fn a_report_goes_next_to_the_shots() {
    let folder = folder("scene-report");
    let scene: Scene = Scene::parse("{}").expect("a valid scene");
    let file = SceneFile::new(&folder.join("hill.json"), scene);
    let report = Report {
        frames: 4,
        ..Report::default()
    };
    file.keep_report(&report).expect("there is room");
    let text = fs::read_to_string(file.out().join(REPORT_FILE)).expect("it is there");
    let read: serde_json::Value = serde_json::from_str(&text).expect("it is JSON");
    assert_eq!(read["frames"], 4);
    assert!(file.keep_shot("../a.png").is_err());

    fs::remove_dir_all(&folder).expect("it was there");
    fs::write(&folder, "in the way").expect("it is written");
    assert!(file.keep_report(&report).is_err());
    assert!(file.keep_shot("a.png").is_err());
    let _ = fs::remove_file(folder);
}
