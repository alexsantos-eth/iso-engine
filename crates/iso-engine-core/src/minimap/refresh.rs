use super::MinimapConfig;
use crate::grid::WorldCoord;

/// Decides when a minimap has to be made again.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapRefresh {
    centre: Option<WorldCoord>,
    age_ms: f64,
}

impl MapRefresh {
    /// Lets `elapsed_ms` go by. Returns whether the map has to be made again around `centre`.
    pub fn is_due(&mut self, config: &MinimapConfig, centre: WorldCoord, elapsed_ms: f64) -> bool {
        self.age_ms += elapsed_ms;
        let is_due = self.centre != Some(centre) || self.age_ms >= config.refresh_ms;
        if is_due {
            self.centre = Some(centre);
            self.age_ms = 0.0;
        }
        is_due
    }
}

#[cfg(test)]
#[path = "refresh.test.rs"]
mod tests;
