use crate::terrain::{BasicMaterial, LandSurfaces};

/// The limits of an editor, and what the ground turns into at the shore.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MakerConfig<M = BasicMaterial> {
    /// The lowest level a stroke sinks the ground to.
    pub lowest: i32,
    /// The highest level a stroke lifts the ground to.
    pub highest: i32,
    /// What ground that sinks under the shore turns into.
    pub water: M,
    /// What water that rises out of it turns into.
    pub shore: M,
    /// How many strokes can be taken back.
    pub undo_steps: usize,
}

impl<M> MakerConfig<M> {
    /// The engine's own limits, with the materials of a game.
    pub const fn new(water: M, shore: M) -> Self {
        Self {
            lowest: -3,
            highest: 8,
            water,
            shore,
            undo_steps: 40,
        }
    }
}

impl MakerConfig {
    /// The engine's own values, with the plain materials.
    pub const DEFAULT: Self = Self::new(LandSurfaces::DEFAULT.water, LandSurfaces::DEFAULT.shore);
}

impl Default for MakerConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;
