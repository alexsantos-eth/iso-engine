use std::path::PathBuf;

use iso_engine_core::testbed::{PlainScene, Scene, ScriptInput};
use macroquad::prelude::{Image, screen_width};

use super::super::artwork::tests::artwork;
use super::super::play::tests::Stroll;
use super::super::scenery::tests::{Meadow, at};
use super::super::{Actor, EngineConfig, Game, Sky};
use super::*;
use crate::blocks::BlockSet;
use crate::gpu::{GpuSuite, check};

/// A stroll that only goes on while the script walks, and whose day can be changed.
struct Walk {
    stroll: Stroll,
    walking: bool,
    sky: Sky,
}

impl Walk {
    fn new() -> Self {
        Self {
            stroll: Stroll::default(),
            walking: false,
            sky: Sky::DEFAULT,
        }
    }
}

impl Game for Walk {
    type World = Meadow;
    type Look = BlockSet<iso_engine_core::terrain::BasicMaterial>;

    fn step(&mut self, engine: &mut Engine<Meadow>) {
        if self.walking {
            self.stroll.step(engine);
        }
    }

    fn actors(&self, _: f64) -> Vec<Actor<'_>> {
        self.stroll.actors(0.0)
    }

    fn sky(&self) -> Sky {
        self.sky
    }
}

impl Scripted for Walk {
    type Scene = PlainScene;

    fn put_player(&mut self, engine: &mut Engine<Meadow>, cell: WorldCoord) -> Result<(), String> {
        self.stroll.put_player(engine, cell)
    }

    fn play(
        &mut self,
        _: &mut Engine<Meadow>,
        input: ScriptInput,
        _: &[iso_engine_core::testbed::NoActions],
    ) -> Result<(), String> {
        self.walking = input.walk.x > 0.0;
        Ok(())
    }

    fn pin_phase(&mut self, _: &mut Engine<Meadow>, phase: &String) -> Result<(), String> {
        self.sky.night = if phase == "night" { 1.0 } else { 0.0 };
        self.sky.grade.tint.r = 1.0 - self.sky.night;
        Ok(())
    }

    fn complete_report(&self, _: &Engine<Meadow>, report: &mut Report) {
        report.phase = format!("{}", self.sky.night);
    }
}

fn file(name: &str, scene: &str) -> SceneFile {
    let folder = std::env::temp_dir().join(format!("iso-engine-{name}-{}", std::process::id()));
    let scene: Scene = Scene::parse(scene).expect("a valid scene");
    SceneFile::new(&folder.join("scene.json"), scene)
}

fn engine() -> Engine<Meadow> {
    let config = EngineConfig {
        depth_of_field: false,
        ..EngineConfig::DEFAULT
    };
    let mut engine = Engine::new(config, Meadow).expect("valid steps");
    engine.land.make_around(at(0, 0));
    engine
}

fn shot(file: &SceneFile, name: &str) -> Image {
    let path: PathBuf = file.out().join(name);
    let bytes = std::fs::read(path).expect("the shot is there");
    Image::from_file_with_format(&bytes, None).expect("it is a picture")
}

async fn a_scene_is_played_and_kept() {
    let scene = r#"{
        "zoom": 1.25, "player": [60, 0], "edits": [{ "raise": { "at": [62, 2] } }, { "erase": { "at": [63, 3] } }],
        "steps": [
            "settle", { "shot": "day.png" }, { "walk": { "dir": [1, 0], "frames": 3 } },
            { "phase": "night" }, "settle", { "shot": "night.png" },
            { "teleport": [-1, 0] }, { "teleport": [2, 0] },
            { "edit": { "place": { "at": [1, 2], "blueprint": "/post.png" } } }, "settle", { "shot": "there.png" },
            { "phase": "day" }
        ]
    }"#;
    let file = file("scene-played", scene);
    let (engine, game, report) = engine().run_scene(artwork(), Walk::new(), &file).await;

    assert_eq!(report.shots, ["day.png", "night.png", "there.png"]);
    assert_eq!((report.steps_taken, report.steps), (12, 12));
    assert_eq!(report.notes.len(), 1, "{:?}", report.notes);
    assert!(report.notes[0].contains("[63, 3]: nothing stands"));
    assert_eq!(report.player.map(|player| player.cell), Some([2, 0]));
    assert_eq!(report.phase, "0", "the last step counts too");
    let there = |cell| report.entities.iter().any(|entity| entity.cell == cell);
    assert!(there([1, 2]) && there([4, 0]), "{:?}", report.entities);
    assert!(!there([64, 0]), "that is far from the screen");
    assert_eq!(engine.camera.zoom, 1.25);
    assert_eq!(game.stroll.steps, 2);

    let (day, night) = (shot(&file, "day.png"), shot(&file, "night.png"));
    assert_eq!(f32::from(day.width), screen_width());
    let redness = |image: &Image| -> u32 {
        let pixels = image.get_image_data().iter();
        pixels.map(|pixel| u32::from(pixel[0])).sum()
    };
    assert!(redness(&day) > 0 && redness(&night) * 2 < redness(&day));
    assert!(file.out().join("report.json").exists());
    let _ = std::fs::remove_dir_all(file.out().parent().expect("a folder"));
}

async fn a_scene_with_nowhere_to_write_says_so() {
    let file = file("scene-lost", "{}");
    let folder = file.out().parent().expect("a folder").to_owned();
    std::fs::write(&folder, "in the way").expect("it is written");
    let (_, _, report) = engine().run_scene(artwork(), Walk::new(), &file).await;
    assert!(report.shots.is_empty());
    assert_eq!(report.notes.len(), 1, "{:?}", report.notes);
    let _ = std::fs::remove_file(folder);
}

#[test]
fn scenes_are_played() {
    GpuSuite::DEFAULT.run(
        "game::scripted::tests::scenes_are_played",
        &[
            ("a scene", || check(a_scene_is_played_and_kept())),
            ("no folder", || {
                check(a_scene_with_nowhere_to_write_says_so())
            }),
        ],
    );
}
