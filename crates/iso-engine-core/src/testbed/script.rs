use super::{PlainScene, SceneAction, SceneKind, Step};
use crate::projection::GridPoint;

/// What the player asks for in a frame of a scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScriptInput {
    /// The way they walk, along the axes of the world and of length 1, or 0 to stand still.
    pub walk: GridPoint,
    /// Whether they run.
    pub run: bool,
    /// Whether they press jump in this frame.
    pub jump: bool,
}

impl ScriptInput {
    /// Nothing at all.
    pub const NONE: Self = Self {
        walk: GridPoint { x: 0.0, y: 0.0 },
        run: false,
        jump: false,
    };
}

impl Default for ScriptInput {
    fn default() -> Self {
        Self::NONE
    }
}

/// What to do in one frame of a scene, in the order of its fields.
#[derive(Clone, Debug, PartialEq)]
pub struct ScriptFrame<K: SceneKind = PlainScene> {
    /// The moment of the day to go to.
    pub phase: Option<K::Phase>,
    /// The cell to put the player on.
    pub teleport: Option<[i32; 2]>,
    /// The changes to the world, in order.
    pub edits: Vec<K::Edit>,
    /// What the player asks for.
    pub input: ScriptInput,
    /// What the game does of its own, in order.
    pub actions: Vec<K::Action>,
    /// The names of the shots to keep once it is drawn.
    pub shots: Vec<String>,
    /// Whether the scene is over. Such a frame is not drawn, but what it changes still counts.
    pub done: bool,
    /// Why it is over, when it did not get to the end.
    pub note: Option<String>,
}

impl<K: SceneKind> Default for ScriptFrame<K> {
    fn default() -> Self {
        Self {
            phase: None,
            teleport: None,
            edits: Vec::new(),
            input: ScriptInput::NONE,
            actions: Vec::new(),
            shots: Vec::new(),
            done: false,
            note: None,
        }
    }
}

/// `dir` with a length of 1, or 0 if it has none.
fn unit([x, y]: [f64; 2]) -> GridPoint {
    let length = x.hypot(y);
    if !length.is_finite() || length <= f64::EPSILON {
        return ScriptInput::NONE.walk;
    }
    GridPoint {
        x: x / length,
        y: y / length,
    }
}

/// The steps of a scene, and how far along it is.
#[derive(Clone, Debug)]
pub struct Script<K: SceneKind = PlainScene> {
    steps: Vec<Step<K>>,
    at: usize,
    /// Frames left of the step it is at, once it has begun.
    left: Option<u32>,
    frames: u32,
    max_frames: u32,
    /// What was going on in the last frame and a shot would still show.
    ongoing: Option<K::Action>,
}

impl<K: SceneKind> Script<K> {
    /// The script of `steps`, which gives up after `max_frames`.
    pub const fn new(steps: Vec<Step<K>>, max_frames: u32) -> Self {
        Self {
            steps,
            at: 0,
            left: None,
            frames: 0,
            max_frames,
            ongoing: None,
        }
    }

    /// How many frames it has taken.
    pub const fn frames(&self) -> u32 {
        self.frames
    }

    /// How many steps it has finished.
    pub const fn taken(&self) -> usize {
        self.at
    }

    /// How many steps it has.
    pub const fn steps(&self) -> usize {
        self.steps.len()
    }

    /// The next frame. `settled` says whether the last one showed a world with nothing left to make or to change.
    pub fn frame(&mut self, settled: bool) -> ScriptFrame<K> {
        let mut frame = ScriptFrame::default();
        let ongoing = self.ongoing.take();
        if self.frames >= self.max_frames && self.at < self.steps.len() {
            frame.done = true;
            frame.note = Some(format!(
                "it gave up at step {} of {}, after {} frames",
                self.at + 1,
                self.steps.len(),
                self.frames
            ));
            return frame;
        }
        let mut settled = settled;
        while let Some(step) = self.steps.get(self.at).cloned() {
            let takes_time = match step {
                Step::Phase(phase) => {
                    frame.phase = Some(phase);
                    settled = false;
                    self.next()
                }
                Step::Teleport(cell) => {
                    frame.teleport = Some(cell);
                    settled = false;
                    self.next()
                }
                Step::Edit(edit) => {
                    frame.edits.push(edit);
                    settled = false;
                    self.next()
                }
                Step::Settle => {
                    if settled {
                        self.next()
                    } else {
                        true
                    }
                }
                Step::Shot(name) => {
                    frame.shots.push(name);
                    frame.actions.extend(ongoing.clone());
                    self.ongoing = ongoing.clone();
                    self.hold(1)
                }
                Step::Jump => {
                    frame.input.jump = true;
                    self.hold(1)
                }
                Step::Wait { frames } => self.hold(frames),
                Step::Walk { dir, frames, run } => {
                    let held = self.hold(frames);
                    if held {
                        frame.input.walk = unit(dir);
                        frame.input.run = run;
                    }
                    held
                }
                Step::Act(action) => match action.frames() {
                    None => {
                        frame.actions.push(action);
                        settled = false;
                        self.next()
                    }
                    Some(frames) => {
                        let held = self.hold(frames);
                        if held {
                            self.ongoing = action.lasts_through_shots().then(|| action.clone());
                            frame.actions.push(action);
                        }
                        held
                    }
                },
            };
            if takes_time {
                self.frames += 1;
                return frame;
            }
        }
        frame.done = true;
        frame
    }

    /// Goes to the next step within the same frame.
    fn next(&mut self) -> bool {
        self.at += 1;
        false
    }

    /// Spends one of the `frames` of the step it is at, and says whether there was one to spend.
    fn hold(&mut self, frames: u32) -> bool {
        let left = self.left.take().unwrap_or(frames);
        if left > 1 {
            self.left = Some(left - 1);
        } else {
            self.at += 1;
        }
        left > 0
    }
}

#[cfg(test)]
#[path = "script.test.rs"]
mod tests;
