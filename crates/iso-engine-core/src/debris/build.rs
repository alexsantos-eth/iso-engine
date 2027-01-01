use super::blast::{Fragment, Pose};
use super::config::DebrisConfig;

impl DebrisConfig {
    /// Milliseconds from the first piece leaving the ground to the last one settling in place.
    pub fn build_ms(&self, fragments: &[Fragment]) -> f64 {
        fragments
            .iter()
            .map(|fragment| self.delay_of(fragment) + self.flight_length(fragment) * 1000.0)
            .fold(0.0, f64::max)
    }

    /// Milliseconds a piece waits before it flies in.
    fn delay_of(&self, fragment: &Fragment) -> f64 {
        self.build_delay_ms * fragment.start[2].max(0.0)
    }

    /// How a piece looks `ms` into a build, the blast run backwards; `None` before it sets off.
    pub fn build_pose_at(&self, fragment: &Fragment, ms: f64) -> Option<Pose> {
        let flight = self.flight_length(fragment);
        let into = (ms - self.delay_of(fragment)) / 1000.0;
        if into < 0.0 {
            return None;
        }
        let done = (into / flight.max(f64::EPSILON)).min(1.0);
        let grown = (done / self.build_fade_in).min(1.0);
        Some(Pose {
            at: self.flight_at(fragment, flight - into.min(flight)),
            scale: self.min_scale + (1.0 - self.min_scale) * grown,
            alpha: grown,
        })
    }
}

#[cfg(test)]
#[path = "build.test.rs"]
mod tests;
