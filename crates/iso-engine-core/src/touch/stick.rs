use crate::actors::WalkerConfig;
use crate::projection::GridPoint;

/// How the push of a stick becomes a walk.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StickConfig {
    /// Share of its travel under which it is at rest.
    pub deadzone: f64,
    /// Share of its travel from which it runs.
    pub run_at: f64,
    /// Share it has to come back under to stop running.
    pub walk_under: f64,
    /// Columns a second of whoever it moves, walking.
    pub walk_speed: f64,
    /// Columns a second of whoever it moves, running.
    pub run_speed: f64,
}

/// What a stick asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StickReading {
    /// Where to walk on the ground, as a share of the speed it walks or runs at.
    pub walk: GridPoint,
    /// How far it is pushed, from 0 to 1.
    pub magnitude: f64,
    /// Whether it asks to run.
    pub run: bool,
}

impl StickConfig {
    /// A stick for the default walker.
    pub const DEFAULT: Self = Self {
        deadzone: 0.18,
        run_at: 0.8,
        walk_under: 0.65,
        walk_speed: WalkerConfig::DEFAULT.walk_speed,
        run_speed: WalkerConfig::DEFAULT.run_speed,
    };

    /// Columns a second a push of `magnitude` asks for: it grows all the way, without a jump where running starts.
    pub fn speed(&self, magnitude: f64) -> f64 {
        let walk = self.walk_speed * magnitude.min(self.run_at);
        if magnitude <= self.run_at {
            return walk;
        }
        let past = (magnitude - self.run_at) / (1.0 - self.run_at);
        walk + (self.run_speed - walk) * past.min(1.0)
    }

    /// Reads a stick pushed `(dx, dy)` pixels from its centre, when it goes `radius` far.
    pub fn read(&self, (dx, dy): (f64, f64), radius: f64, was_running: bool) -> StickReading {
        if radius <= 0.0 {
            return StickReading::default();
        }
        let len = dx.hypot(dy);
        let magnitude = (len / radius).min(1.0);
        if magnitude < self.deadzone || len == 0.0 {
            return StickReading::default();
        }
        let across = dx / len;
        let up = -dy / len;
        let raw_x = across + up;
        let raw_y = up - across;
        let raw_len = raw_x.hypot(raw_y);
        let run = magnitude >= self.run_at || (was_running && magnitude >= self.walk_under);
        let full = if run { self.run_speed } else { self.walk_speed };
        let reach = self.speed(magnitude) / full;
        StickReading {
            walk: GridPoint {
                x: raw_x / raw_len * reach,
                y: raw_y / raw_len * reach,
            },
            magnitude,
            run,
        }
    }
}

impl Default for StickConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// An offset cut to `radius`, so that the knob never leaves its base.
pub fn clamp_offset(dx: f64, dy: f64, radius: f64) -> (f64, f64) {
    let len = dx.hypot(dy);
    if len <= radius || len == 0.0 {
        return (dx, dy);
    }
    (dx / len * radius, dy / len * radius)
}

/// Two walks at once, such as the keyboard's and the stick's, no faster than one.
pub fn add_walks(one: GridPoint, other: GridPoint) -> GridPoint {
    let (x, y) = (one.x + other.x, one.y + other.y);
    let len = x.hypot(y).max(1.0);
    GridPoint {
        x: x / len,
        y: y / len,
    }
}

#[cfg(test)]
#[path = "stick.test.rs"]
mod tests;
