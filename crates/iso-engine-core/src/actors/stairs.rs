use super::config::{LedgeConfig, StairsConfig};
use crate::det_math::{cos, sin};
use std::f64::consts::PI;

/// A smooth start and stop from `0` to `1`.
fn harmonic(t: f64) -> f64 {
    let clamped = t.clamp(0.0, 1.0);
    (1.0 - cos(PI * clamped)) / 2.0
}

impl StairsConfig {
    /// The tread a walk of `progress` (0 to 1) is on, and how far it is onto it.
    fn tread(&self, progress: f64) -> (f64, f64) {
        let steps = f64::from(self.steps);
        let walked = progress.clamp(0.0, 1.0) * steps;
        let tread = walked.floor().min(steps - 1.0);
        (tread, ((walked - tread) / self.lift_share).min(1.0))
    }

    /// Share of the flight's height risen at `progress` (0 to 1): one tread at a time.
    pub fn rise(&self, progress: f64) -> f64 {
        let (tread, onto) = self.tread(progress);
        ((tread + harmonic(onto)) / f64::from(self.steps)).min(1.0)
    }

    /// Blocks the body is over the tread under its feet at `progress` (0 to 1).
    pub fn hop_at(&self, progress: f64) -> f64 {
        let (_, onto) = self.tread(progress);
        self.hop * sin(PI * onto)
    }

    /// Share of the slide onto the centreline done at `progress` (0 to 1).
    pub fn align(&self, progress: f64) -> f64 {
        harmonic(progress / self.align_share)
    }
}

impl LedgeConfig {
    /// Share of its height a climb has risen at `progress` (0 to 1).
    pub fn rise(&self, progress: f64) -> f64 {
        harmonic(progress / self.rise_share)
    }

    /// Share of the way over the edge a climb has gone at `progress` (0 to 1).
    pub fn advance(&self, progress: f64) -> f64 {
        harmonic((progress - self.rise_share) / (1.0 - self.rise_share))
    }
}

#[cfg(test)]
#[path = "stairs.test.rs"]
mod tests;
