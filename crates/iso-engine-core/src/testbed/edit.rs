use std::num::NonZeroU32;

use serde::Deserialize;

use crate::grid::WorldCoord;
use crate::terrain::BasicMaterial;

/// Times an edit is done when it does not say.
const ONCE: NonZeroU32 = NonZeroU32::MIN;

/// [`ONCE`], as serde asks for it.
const fn once() -> NonZeroU32 {
    ONCE
}

/// A change to the world of a scene.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase", deny_unknown_fields)]
pub enum SceneEdit<M = BasicMaterial> {
    /// Lifts the ground some blocks.
    Raise {
        /// The cell.
        at: [i32; 2],
        /// How many blocks; one by default.
        #[serde(default = "once")]
        times: NonZeroU32,
    },
    /// Sinks the ground some blocks.
    Lower {
        /// The cell.
        at: [i32; 2],
        /// How many blocks; one by default.
        #[serde(default = "once")]
        times: NonZeroU32,
    },
    /// Changes what the ground is made of.
    Surface {
        /// The cell.
        at: [i32; 2],
        /// The new material.
        material: M,
    },
    /// Puts something up.
    Place {
        /// The cell it is anchored to.
        at: [i32; 2],
        /// The name a save of the game gives to what it is.
        blueprint: String,
    },
    /// Takes away what stands on a cell.
    Erase {
        /// The cell.
        at: [i32; 2],
    },
}

impl<M> SceneEdit<M> {
    /// The cell it changes.
    pub const fn cell(&self) -> WorldCoord {
        let (Self::Raise { at, .. }
        | Self::Lower { at, .. }
        | Self::Surface { at, .. }
        | Self::Place { at, .. }
        | Self::Erase { at }) = self;
        WorldCoord { x: at[0], y: at[1] }
    }
}

#[cfg(test)]
#[path = "edit.test.rs"]
mod tests;
