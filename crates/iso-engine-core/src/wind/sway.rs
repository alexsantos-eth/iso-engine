use std::f64::consts::TAU;

use super::WindConfig;
use crate::assets::SwayParams;
use crate::terrain::derive_seed;

/// Where in its sway the thing with this id is, in radians from 0 to a full turn.
pub fn sway_phase(id: &str) -> f64 {
    let hash = derive_seed(0, &format!("sway@{id}"));
    (hash as f64 / 18_446_744_073_709_551_616.0) * 2.0 * std::f64::consts::PI
}

impl WindConfig {
    /// How far the top of a sprite leans to the right at `time_ms` in a wind of `strength`, in pixels.
    pub fn sway(&self, sway: &SwayParams, phase: f64, time_ms: f64, strength: f64) -> f64 {
        let angle = TAU * time_ms / sway.period + phase;
        let wave = (1.0 - self.sway_gust) * angle.sin()
            + self.sway_gust * (self.sway_gust_rate * angle + phase).sin();
        sway.amplitude * strength * wave
    }
}

#[cfg(test)]
#[path = "sway.test.rs"]
mod tests;
