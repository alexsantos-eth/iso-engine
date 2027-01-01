use super::geometry::ground_point_below;
use crate::actors::{LedgeConfig, RenderPosition};
use crate::projection::{GridPoint, ProjectionConfig};

/// How a camera goes up and down with who it follows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusConfig {
    /// Real milliseconds it takes to rise one block onto a higher top.
    pub rise_ms_per_block: f64,
    /// Share of that time the rise itself lasts; the rest it waits at the top.
    pub rise_share: f64,
    /// Real milliseconds the level shown takes to settle; `0` turns smoothing off.
    pub smooth_ms: f64,
    /// Blocks from its level under which it settles, once it is slow enough.
    pub snap: f64,
    /// Blocks per second under which it counts as slow.
    pub snap_speed: f64,
}

impl FocusConfig {
    /// The engine's own values: a rise as long as the climb of a ledge.
    pub const DEFAULT: Self = Self {
        rise_ms_per_block: 600.0,
        rise_share: LedgeConfig::DEFAULT.rise_share,
        smooth_ms: 65.0,
        snap: 0.002,
        snap_speed: 0.05,
    };

    /// Share of a rise of `blocks` done `ms` milliseconds after it started.
    fn risen(&self, ms: f64, blocks: f64) -> f64 {
        let curve = LedgeConfig {
            rise_share: self.rise_share,
            ..LedgeConfig::DEFAULT
        };
        curve.rise(ms / (blocks * self.rise_ms_per_block))
    }
}

impl Default for FocusConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// A rise onto a higher top in progress, from the level the camera was at to the one it aims at.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rise {
    from: f64,
    to: f64,
    ms: f64,
}

/// The level of the world a camera that follows someone looks at, in blocks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraFocus {
    /// The level it wants to look at: the top under who it follows, or its feet while they are lower.
    aim: f64,
    /// The level it heads for: the aim, or part way up a [`Rise`] onto a higher one.
    eased: f64,
    /// The level it shows: [`Self::eased`], smoothed by a spring.
    shown: f64,
    /// Blocks per second the shown level moves at.
    speed: f64,
    rise: Option<Rise>,
    config: FocusConfig,
}

impl CameraFocus {
    /// A focus settled on the top `at` stands on, with the engine's own values.
    pub fn new(at: &RenderPosition) -> Self {
        Self::with_config(at, FocusConfig::DEFAULT)
    }

    /// A focus settled on the top `at` stands on.
    pub fn with_config(at: &RenderPosition, config: FocusConfig) -> Self {
        let top = at.elevation;
        Self {
            aim: top,
            eased: top,
            shown: top,
            speed: 0.0,
            rise: None,
            config,
        }
    }

    /// The level it shows now: what the last [`advance`](Self::advance) returned.
    pub fn level(&self) -> f64 {
        self.shown
    }

    /// The level it heads for, before it is smoothed.
    pub fn aim_level(&self) -> f64 {
        self.eased
    }

    /// Whether it is still rising onto a higher top.
    pub fn rising(&self) -> bool {
        self.rise.is_some()
    }

    /// The level to show for someone at `at`, `elapsed_ms` real milliseconds after the last frame.
    ///
    /// With `follows_feet`, for climbs and flights, it goes up with the feet; otherwise jumps do not move it.
    pub fn advance(&mut self, at: &RenderPosition, follows_feet: bool, elapsed_ms: f64) -> f64 {
        let smooth_ms = self.config.smooth_ms;
        let top = at.elevation;
        self.aim = if follows_feet {
            top + at.height
        } else if at.height > 0.0 {
            self.aim.min(top + at.height)
        } else {
            top
        };
        if follows_feet || self.aim <= self.eased {
            self.eased = self.aim;
            self.rise = None;
        } else {
            let elapsed = if elapsed_ms.is_finite() && elapsed_ms > 0.0 {
                elapsed_ms
            } else {
                0.0
            };
            let mut rise = match self.rise {
                Some(rise) if rise.to == self.aim => rise,
                _ => Rise {
                    from: self.eased,
                    to: self.aim,
                    ms: 0.0,
                },
            };
            rise.ms += elapsed;
            let risen = self.config.risen(rise.ms, rise.to - rise.from);
            self.eased = if risen < 1.0 {
                rise.from + (rise.to - rise.from) * risen
            } else {
                self.aim
            };
            self.rise = Some(rise);
        }
        let smoothing =
            smooth_ms.is_finite() && smooth_ms > 0.0 && elapsed_ms.is_finite() && elapsed_ms > 0.0;
        if smoothing {
            let dt = elapsed_ms / 1000.0;
            let omega = 2.0 / (smooth_ms / 1000.0);
            let x = omega * dt;
            let decay = 1.0 / (1.0 + x + 0.48 * x * x + 0.235 * x * x * x);
            let behind = self.shown - self.eased;
            let pull = (self.speed + omega * behind) * dt;
            self.speed = (self.speed - omega * pull) * decay;
            self.shown = self.eased + (behind + pull) * decay;
            if (self.eased - self.shown).abs() < self.config.snap
                && self.speed.abs() < self.config.snap_speed
            {
                self.shown = self.eased;
                self.speed = 0.0;
            }
        } else {
            self.shown = self.eased;
            self.speed = 0.0;
        }
        self.shown
    }

    /// The ground point the camera centres on to show `at` at the level of the last [`advance`](Self::advance).
    pub fn ground(&self, at: &RenderPosition, projection: ProjectionConfig) -> GridPoint {
        ground_point_below(GridPoint { x: at.x, y: at.y }, self.shown, projection)
    }
}

#[cfg(test)]
#[path = "focus.test.rs"]
mod tests;
