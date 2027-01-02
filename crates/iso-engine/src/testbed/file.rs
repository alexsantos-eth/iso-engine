use std::fs;
use std::path::{Path, PathBuf};

use iso_engine_core::testbed::{
    PlainScene, REPORT_FILE, Report, Scene, SceneKind, out_dir, scene_argument, shot_path,
};
use macroquad::prelude::get_screen_data;

/// A scene, and the file it was read from.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneFile<K: SceneKind = PlainScene> {
    /// What it says.
    pub scene: Scene<K>,
    out: PathBuf,
}

impl<K: SceneKind> SceneFile<K> {
    /// `scene` as if it had been read from `path`.
    pub fn new(path: &Path, scene: Scene<K>) -> Self {
        Self {
            out: out_dir(path, &scene.out),
            scene,
        }
    }

    /// Reads the scene at `path`, or says what is wrong with it.
    pub fn read(path: &Path) -> Result<Self, String> {
        let about = |error: String| format!("{}: {error}", path.display());
        let text = fs::read_to_string(path).map_err(|error| about(error.to_string()))?;
        let scene = Scene::parse(&text).map_err(about)?;
        Ok(Self::new(path, scene))
    }

    /// The scene the game was started with, as `--scene <file>`. In a browser there is none.
    pub fn from_args() -> Result<Option<Self>, String> {
        scene_argument(std::env::args())
            .map(|path| Self::read(&path))
            .transpose()
    }

    /// The folder its shots and its report go to.
    pub fn out(&self) -> &Path {
        &self.out
    }

    /// Keeps what is on screen as the shot `name`.
    pub(crate) fn keep_shot(&self, name: &str) -> Result<(), String> {
        let path = shot_path(&self.out, name).ok_or_else(|| format!("{name} is no shot name"))?;
        self.make_folder()?;
        get_screen_data().export_png(&path.to_string_lossy());
        println!("shot: {}", path.display());
        Ok(())
    }

    /// Writes `report` next to the shots, and prints what it came to.
    pub(crate) fn keep_report(&self, report: &Report) -> Result<(), String> {
        let path = self.out.join(REPORT_FILE);
        let text = serde_json::to_string_pretty(report).map_err(|error| error.to_string())?;
        self.make_folder()?;
        fs::write(&path, text).map_err(|error| format!("{}: {error}", path.display()))?;
        println!("report: {}\n{}", path.display(), report.summary());
        Ok(())
    }

    fn make_folder(&self) -> Result<(), String> {
        fs::create_dir_all(&self.out).map_err(|error| format!("{}: {error}", self.out.display()))
    }
}

#[cfg(test)]
#[path = "file.test.rs"]
mod tests;
