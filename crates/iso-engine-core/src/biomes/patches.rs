use crate::terrain::{NoiseField, quantile, sorted_samples};

/// The size of some patches and how much they cover.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PatchConfig {
    /// About the width of a patch, in columns.
    pub scale: f64,
    /// Share of fine noise, which roughens the edges.
    pub detail: f64,
    /// Share of the columns they cover, from 0 to 1.
    pub share: f64,
}

impl PatchConfig {
    /// The engine's own values: small lakes.
    pub const DEFAULT: Self = Self {
        scale: 10.0,
        detail: 0.35,
        share: 0.16,
    };
}

impl Default for PatchConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Patches scattered over the world, such as lakes or clearings.
#[derive(Clone, Debug)]
pub struct Patches {
    field: NoiseField,
    below: f64,
}

impl Patches {
    /// The patches of `seed` called `label`; each label scatters its own.
    pub fn new(seed: u64, label: &str, config: PatchConfig) -> Self {
        let field = NoiseField::new(seed, label, config.scale, config.detail);
        let below = quantile(&sorted_samples(&field), config.share);
        Self { field, below }
    }

    /// Whether column `(x, y)` is in one of them.
    pub fn covers(&self, x: i32, y: i32) -> bool {
        self.field.sample(x, y) < self.below
    }
}

#[cfg(test)]
#[path = "patches.test.rs"]
mod tests;
