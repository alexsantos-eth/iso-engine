use std::path::{Path, PathBuf};

use super::{PlainScene, Report, Scene, SceneKind, Script, ScriptFrame, is_shot_name};

/// The argument that gives a game a scene to play.
pub const SCENE_FLAG: &str = "--scene";

/// The name of the report a run leaves next to its shots.
pub const REPORT_FILE: &str = "report.json";

/// The file named by `--scene <file>` or `--scene=<file>` in `arguments`.
pub fn scene_argument(arguments: impl IntoIterator<Item = String>) -> Option<PathBuf> {
    let mut arguments = arguments.into_iter();
    while let Some(argument) = arguments.next() {
        if argument == SCENE_FLAG {
            return arguments.next().map(PathBuf::from);
        }
        let tail = argument.strip_prefix(SCENE_FLAG);
        if let Some(path) = tail.and_then(|tail| tail.strip_prefix('=')) {
            return Some(PathBuf::from(path));
        }
    }
    None
}

/// The folder that the scene in the file `scene` writes in, when it asks for `out`.
pub fn out_dir(scene: &Path, out: &str) -> PathBuf {
    scene.parent().unwrap_or(Path::new("")).join(out)
}

/// The file of the shot `name` in `out`, or `None` if it is no name for one.
pub fn shot_path(out: &Path, name: &str) -> Option<PathBuf> {
    is_shot_name(name).then(|| out.join(name))
}

/// A scene being played, and what it has come to so far.
#[derive(Clone, Debug)]
pub struct SceneRun<K: SceneKind = PlainScene> {
    script: Script<K>,
    shots: Vec<String>,
    notes: Vec<String>,
}

impl<K: SceneKind> SceneRun<K> {
    /// A run of `scene` from its first step.
    pub fn new(scene: &Scene<K>) -> Self {
        Self {
            script: Script::new(scene.steps.clone(), scene.max_frames),
            shots: Vec::new(),
            notes: Vec::new(),
        }
    }

    /// The next frame; see [`Script::frame`].
    pub fn frame(&mut self, settled: bool) -> ScriptFrame<K> {
        let frame = self.script.frame(settled);
        self.notes.extend(frame.note.clone());
        frame
    }

    /// Takes note of something that did not go as the scene asked.
    pub fn note(&mut self, note: impl Into<String>) {
        self.notes.push(note.into());
    }

    /// Takes note of `outcome` if it is an error.
    pub fn check(&mut self, outcome: Result<(), String>) {
        self.notes.extend(outcome.err());
    }

    /// Takes note of a shot that was kept.
    pub fn kept(&mut self, shot: impl Into<String>) {
        self.shots.push(shot.into());
    }

    /// What it has come to, without the player, what stands there or the moment of the day.
    pub fn report(&self) -> Report {
        Report {
            frames: self.script.frames(),
            steps_taken: self.script.taken(),
            steps: self.script.steps(),
            shots: self.shots.clone(),
            notes: self.notes.clone(),
            ..Report::default()
        }
    }
}

#[cfg(test)]
#[path = "run.test.rs"]
mod tests;
