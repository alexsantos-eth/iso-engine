use serde::Serialize;
use serde_json::{Map, Value};

use crate::actors::column_of;
use crate::projection::GridPoint;

/// Where the player ended.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct ReportPlayer {
    /// World `x`.
    pub x: f64,
    /// World `y`.
    pub y: f64,
    /// The level of their feet, in blocks.
    pub elevation: f64,
    /// The cell they are on.
    pub cell: [i32; 2],
}

impl ReportPlayer {
    /// Someone at `at` whose feet are at the level `elevation`.
    pub fn new(at: GridPoint, elevation: f64) -> Self {
        let cell = column_of(at);
        Self {
            x: at.x,
            y: at.y,
            elevation,
            cell: [cell.x, cell.y],
        }
    }
}

/// Something that stands where the scene ended.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct ReportEntity {
    /// The cell it is anchored to.
    pub cell: [i32; 2],
    /// The level it stands at, in blocks.
    pub elevation: i32,
    /// The name a save of the game gives to what it is.
    pub blueprint: String,
}

/// What a scene came to, for whoever could not see it.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    /// How many frames it took.
    pub frames: u32,
    /// How many of its steps it finished.
    pub steps_taken: usize,
    /// How many steps it has.
    pub steps: usize,
    /// The shots it kept, in order.
    pub shots: Vec<String>,
    /// The moment of the day it ended at.
    pub phase: String,
    /// Where the player ended, if there was one.
    pub player: Option<ReportPlayer>,
    /// What stands in the part of the world on screen, cell by cell.
    pub entities: Vec<ReportEntity>,
    /// What did not go as the scene asked.
    pub notes: Vec<String>,
    /// What the game adds.
    #[serde(flatten)]
    pub extras: Map<String, Value>,
}

impl Report {
    /// The line to print at the end.
    pub fn summary(&self) -> String {
        format!(
            "scene: {} of {} steps in {} frames, {} shot(s), {} note(s)",
            self.steps_taken,
            self.steps,
            self.frames,
            self.shots.len(),
            self.notes.len()
        )
    }

    /// Puts `entities` in, in the same order whatever the order they come in.
    pub fn with_entities(self, entities: impl IntoIterator<Item = ReportEntity>) -> Self {
        let mut entities: Vec<ReportEntity> = entities.into_iter().collect();
        entities.sort();
        entities.dedup();
        Self { entities, ..self }
    }
}

#[cfg(test)]
#[path = "report.test.rs"]
mod tests;
