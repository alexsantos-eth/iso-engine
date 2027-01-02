/// How a loading bar moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ProgressConfig {
    /// How full it gets, at most, before everything has loaded.
    pub cap: f32,
    /// How fast it reaches what has really loaded: the share of the gap it covers in a second, as a rate.
    pub chase: f32,
    /// How fast it creeps towards its cap when nothing new has loaded.
    pub creep: f32,
}

impl ProgressConfig {
    /// A bar that never stands still.
    pub const DEFAULT: Self = Self {
        cap: 0.97,
        chase: 6.0,
        creep: 0.08,
    };
}

impl Default for ProgressConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// A loading bar: it always moves forward, and is only full when everything has loaded.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Progress {
    config: ProgressConfig,
    shown: f32,
}

impl Progress {
    /// An empty bar that moves as `config` says.
    pub const fn with_config(config: ProgressConfig) -> Self {
        Self { config, shown: 0.0 }
    }

    /// How full it is, from 0 to 1.
    pub const fn shown(&self) -> f32 {
        self.shown
    }

    /// Moves it for `seconds` with a share `loaded` of the game really there, and says how full it is.
    pub fn advance(&mut self, loaded: f32, seconds: f32) -> f32 {
        let loaded = loaded.clamp(0.0, 1.0);
        let cap = if loaded >= 1.0 { 1.0 } else { self.config.cap };
        let covered = |rate: f32| 1.0 - (-rate * seconds.max(0.0)).exp();
        let chase = (loaded - self.shown).max(0.0) * covered(self.config.chase);
        let creep = (cap - self.shown).max(0.0) * covered(self.config.creep);
        self.shown = (self.shown + chase + creep).min(cap);
        self.shown
    }
}

#[cfg(test)]
#[path = "progress.test.rs"]
mod tests;
