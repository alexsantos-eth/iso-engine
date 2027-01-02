use crate::loading::DEFAULT_GROUP;

/// How a [`Mixer`](super::Mixer) plays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AudioConfig {
    /// The volume of everything, from 0 to 1.
    pub volume: f64,
    /// Below this level a bed is stopped, since nobody would hear it.
    pub silence: f64,
    /// Milliseconds a bed takes to cover half the way to another level.
    pub ease_half_life_ms: f64,
    /// How many of the last sounds played are remembered, for tests and tools.
    pub remembered: usize,
    /// How many files are asked for at once.
    pub at_once: usize,
}

impl AudioConfig {
    /// Everything at its own volume.
    pub const DEFAULT: Self = Self {
        volume: 1.0,
        silence: 0.005,
        ease_half_life_ms: 180.0,
        remembered: 4096,
        at_once: DEFAULT_GROUP,
    };
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;
