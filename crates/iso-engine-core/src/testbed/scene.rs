use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use super::{PlainScene, SceneAction, SceneKind};

/// The most frames a run takes when its scene does not say: thirty seconds of steps of 50 ms.
pub const DEFAULT_MAX_FRAMES: u32 = 600;

/// The folder a run writes in when its scene does not say, next to the scene.
pub const DEFAULT_OUT: &str = "shots";

/// The fields that every scene may have. Any other belongs to the game.
const FIELDS: [&str; 8] = [
    "seed",
    "window",
    "zoom",
    "phase",
    "player",
    "edits",
    "out",
    "maxFrames",
];

/// The steps that every scene may take. Any other belongs to the game.
const STEPS: [&str; 8] = [
    "walk", "jump", "wait", "settle", "teleport", "phase", "edit", "shot",
];

/// One thing a run does, in the order the scene lists them.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(
    rename_all = "lowercase",
    deny_unknown_fields,
    bound(deserialize = "K: SceneKind")
)]
pub enum Step<K: SceneKind = PlainScene> {
    /// Walks for a number of frames.
    Walk {
        /// The way, along the axes of the world.
        dir: [f64; 2],
        /// For how long.
        frames: u32,
        /// Whether they run.
        #[serde(default)]
        run: bool,
    },
    /// Presses jump for one frame.
    Jump,
    /// Lets a number of frames go by.
    Wait {
        /// How many.
        frames: u32,
    },
    /// Waits until the world around the player is made and nothing in its light is still changing.
    Settle,
    /// Puts the player on a cell.
    Teleport([i32; 2]),
    /// Stays at a moment of the day from here on.
    Phase(K::Phase),
    /// Changes the world.
    Edit(K::Edit),
    /// Keeps the frame as a PNG with this name.
    Shot(String),
    /// Does something of the game's own.
    #[serde(skip)]
    Act(K::Action),
}

/// What the game is to do and to show, without anyone at the keyboard.
#[derive(Clone, Debug, PartialEq)]
pub struct Scene<K: SceneKind = PlainScene> {
    /// The seed of the world; without one, the game chooses.
    pub seed: Option<u64>,
    /// The size of the window, in pixels.
    pub window: Option<[u32; 2]>,
    /// The zoom of the camera; without one, that of the game.
    pub zoom: Option<f64>,
    /// The moment of the day it starts at, and stays at.
    pub phase: Option<K::Phase>,
    /// The cell the player starts on.
    pub player: Option<[i32; 2]>,
    /// What is changed before the first step.
    pub edits: Vec<K::Edit>,
    /// What happens, in order. A scene without steps settles and takes one shot, `scene.png`.
    pub steps: Vec<Step<K>>,
    /// The folder it writes in, from that of its own file.
    pub out: String,
    /// The most frames it takes before it gives up.
    pub max_frames: u32,
    /// The fields of the game's own.
    pub extras: K::Extras,
}

/// The fields of a scene that are the engine's, as they are written.
#[derive(Deserialize)]
#[serde(default, rename_all = "camelCase", bound(deserialize = "K: SceneKind"))]
struct Header<K: SceneKind> {
    seed: Option<u64>,
    window: Option<[u32; 2]>,
    zoom: Option<f64>,
    phase: Option<K::Phase>,
    player: Option<[i32; 2]>,
    edits: Vec<K::Edit>,
    out: String,
    max_frames: u32,
}

impl<K: SceneKind> Default for Header<K> {
    fn default() -> Self {
        Self {
            seed: None,
            window: None,
            zoom: None,
            phase: None,
            player: None,
            edits: Vec::new(),
            out: DEFAULT_OUT.to_owned(),
            max_frames: DEFAULT_MAX_FRAMES,
        }
    }
}

/// Whether `name` may be that of a shot: a plain file name ending in `.png`, with no folder of its own.
pub fn is_shot_name(name: &str) -> bool {
    name.strip_suffix(".png")
        .is_some_and(|stem| !stem.is_empty() && !stem.contains(['/', '\\']) && !stem.contains(".."))
}

/// `value` as a `T`, or what is wrong with it.
fn read<T: DeserializeOwned>(value: Value) -> Result<T, String> {
    serde_json::from_value(value).map_err(|error| error.to_string())
}

impl<K: SceneKind> Step<K> {
    /// Reads a step: its name alone, or an object with its name and what it takes.
    fn read(value: Value) -> Result<Self, String> {
        let name = match &value {
            Value::String(name) => Some(name),
            Value::Object(fields) if fields.len() == 1 => fields.keys().next(),
            _ => None,
        };
        let Some(name) = name.cloned() else {
            return Err("a step is its name, or an object with its name alone".to_owned());
        };
        if STEPS.contains(&name.as_str()) {
            return read(value).map_err(|error| format!("{name}: {error}"));
        }
        read(value).map(Self::Act).map_err(|error| {
            let own = STEPS.join(", ");
            format!("{name}: {error}; the steps of every game are {own}")
        })
    }

    /// Whether the frame ends with it, because it takes time.
    pub fn takes_time(&self) -> bool {
        match self {
            Self::Walk { .. } | Self::Jump | Self::Wait { .. } | Self::Shot(_) => true,
            Self::Act(action) => action.frames().is_some(),
            Self::Settle | Self::Teleport(_) | Self::Phase(_) | Self::Edit(_) => false,
        }
    }
}

impl<K: SceneKind> Scene<K> {
    /// Reads a scene written in JSON, or says what is wrong with it.
    pub fn parse(json: &str) -> Result<Self, String> {
        let mut fields: Map<String, Value> =
            serde_json::from_str(json).map_err(|error| error.to_string())?;
        let steps = match fields.remove("steps") {
            None => Vec::new(),
            Some(Value::Array(steps)) => steps,
            Some(_) => return Err("steps: it has to be a list".to_owned()),
        };
        let (own, extras): (Map<_, _>, Map<_, _>) = fields
            .into_iter()
            .partition(|(name, _)| FIELDS.contains(&name.as_str()));
        let header: Header<K> = read(Value::Object(own))?;
        let extras = read(Value::Object(extras)).map_err(|error| {
            let own = FIELDS.join(", ");
            format!("{error}; the fields of every game are steps, {own}")
        })?;
        let mut script = Vec::with_capacity(steps.len().max(2));
        for (at, step) in steps.into_iter().enumerate() {
            script.push(Step::read(step).map_err(|error| format!("step {}: {error}", at + 1))?);
        }
        if script.is_empty() {
            script.extend([Step::Settle, Step::Shot("scene.png".to_owned())]);
        }
        let scene = Self {
            seed: header.seed,
            window: header.window,
            zoom: header.zoom,
            phase: header.phase,
            player: header.player,
            edits: header.edits,
            steps: script,
            out: header.out,
            max_frames: header.max_frames,
            extras,
        };
        scene.check()?;
        K::check(&scene)?;
        Ok(scene)
    }

    /// The names of the shots it asks for, in order.
    pub fn shots(&self) -> impl Iterator<Item = &str> {
        self.steps.iter().filter_map(|step| match step {
            Step::Shot(name) => Some(name.as_str()),
            _ => None,
        })
    }

    /// Says what is wrong with the fields and the steps of the engine, if anything is.
    fn check(&self) -> Result<(), String> {
        if self.max_frames == 0 {
            return Err("maxFrames: a run takes one frame at least".to_owned());
        }
        if self.window.is_some_and(|size| size.contains(&0)) {
            return Err("window: it has to have a size".to_owned());
        }
        if self.zoom.is_some_and(|zoom| zoom <= 0.0) {
            return Err("zoom: it has to be over 0".to_owned());
        }
        let wrong = self.shots().find(|name| !is_shot_name(name));
        wrong.map_or(Ok(()), |name| {
            Err(format!(
                "{name} is not a name for a shot: it has to be a file name ending in .png, with no folder"
            ))
        })
    }
}

#[cfg(test)]
#[path = "scene.test.rs"]
mod tests;
