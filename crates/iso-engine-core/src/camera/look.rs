use std::f32::consts::TAU;

/// The longest step of the springs, in seconds.
const SUBSTEP: f32 = 0.004;
/// The longest frame the view moves for, in seconds.
const LONGEST_FRAME: f32 = 0.05;
/// How close to rest the offset, in pixels, and the zoom stop springing.
const REST: (f32, f32) = (0.05, 0.0005);

/// How the view sways by itself when nobody plays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DriftConfig {
    /// Milliseconds of calm before it starts.
    pub after_ms: f64,
    /// Seconds it takes to come, and to go once someone plays.
    pub fade: (f32, f32),
    /// How far it goes, as a share of the width and of the height of the screen.
    pub reach: (f32, f32),
    /// Seconds it takes to come and go along each axis.
    pub period: (f32, f32),
    /// How much it comes closer and farther, as a share of the zoom.
    pub zoom: f32,
    /// Seconds it takes to come closer and go farther.
    pub zoom_period: f32,
}

impl DriftConfig {
    /// A slow sway that never looks like a loop.
    pub const DEFAULT: Self = Self {
        after_ms: 4000.0,
        fade: (4.0, 0.5),
        reach: (0.015, 0.010),
        period: (11.0, 15.0),
        zoom: 0.018,
        zoom_period: 9.0,
    };
}

impl Default for DriftConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// How far a player can look around, and how the view comes back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LookConfig {
    /// How far the view zooms out and in, as times its own zoom.
    pub zoom: (f32, f32),
    /// How far it can be dragged, as a share of the width and of the height of the screen.
    pub reach: f32,
    /// How hard the springs pull it back, in radians a second.
    pub spring: f32,
    /// How much the springs of the offset and of the zoom are braked; below 1 they bounce.
    pub damping: (f32, f32),
    /// The fastest a release throws the offset, in pixels a second.
    pub fling: f32,
    /// The fastest a release throws the zoom, in times its own zoom a second.
    pub zoom_fling: f32,
    /// What it does by itself when nobody plays; `None` to keep it still.
    pub drift: Option<DriftConfig>,
}

impl LookConfig {
    /// A view that comes back with a little bounce.
    pub const DEFAULT: Self = Self {
        zoom: (0.6, 2.2),
        reach: 0.3,
        spring: 13.0,
        damping: (0.62, 0.62),
        fling: 900.0,
        zoom_fling: 1.2,
        drift: Some(DriftConfig::DEFAULT),
    };

    /// `at`, how far and how fast, pulled to `target` for `seconds`; it stops once it is within `rest`.
    fn pull(
        &self,
        at: (f32, f32),
        target: f32,
        seconds: f32,
        rest: f32,
        damping: f32,
    ) -> (f32, f32) {
        let (mut x, mut v) = at;
        let mut left = seconds;
        while left > 0.0 {
            let dt = left.min(SUBSTEP);
            let accel = -self.spring * self.spring * (x - target) - 2.0 * damping * self.spring * v;
            v += accel * dt;
            x += v * dt;
            left -= dt;
        }
        if (x - target).abs() < rest && v.abs() < rest * 8.0 {
            return (target, 0.0);
        }
        (x, v)
    }
}

impl Default for LookConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// What the player asks of the view this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LookInput {
    /// How far it was dragged, in pixels.
    pub pan: (f32, f32),
    /// Whether it is being dragged.
    pub pan_held: bool,
    /// How many times closer it comes.
    pub zoom_factor: f32,
    /// Whether the zoom is being held.
    pub zoom_held: bool,
    /// Whether nobody is playing, so that the view may drift.
    pub idle: bool,
}

impl Default for LookInput {
    fn default() -> Self {
        Self {
            pan: (0.0, 0.0),
            pan_held: false,
            zoom_factor: 1.0,
            zoom_held: false,
            idle: false,
        }
    }
}

/// A view the player can drag and zoom for a moment: on letting go, it springs back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraLook {
    config: LookConfig,
    offset: (f32, f32),
    velocity: (f32, f32),
    zoom: f32,
    zoom_velocity: f32,
    /// Milliseconds nobody has played.
    quiet_ms: f64,
    /// How much of the drift shows, from 0 to 1.
    drift_gain: f32,
    /// Seconds since the drift started.
    drift_clock: f32,
}

impl CameraLook {
    /// A view at rest with a config of your own.
    pub const fn with_config(config: LookConfig) -> Self {
        Self {
            config,
            offset: (0.0, 0.0),
            velocity: (0.0, 0.0),
            zoom: 1.0,
            zoom_velocity: 0.0,
            quiet_ms: 0.0,
            drift_gain: 0.0,
            drift_clock: 0.0,
        }
    }

    /// How many times closer the view is now.
    pub fn zoom(&self) -> f32 {
        let breath = self.config.drift.map_or(0.0, |drift| {
            self.drift_gain * drift.zoom * (self.drift_clock / drift.zoom_period * TAU).sin()
        });
        self.zoom * (1.0 + breath)
    }

    /// How far the view is from its place now, in pixels of a screen of `size`.
    pub fn offset(&self, size: (f32, f32)) -> (f32, f32) {
        let (dx, dy) = self.config.drift.map_or((0.0, 0.0), |drift| {
            let wave = |period: f32, phase: f32| (self.drift_clock / period * TAU + phase).sin();
            (
                self.drift_gain * size.0 * drift.reach.0 * wave(drift.period.0, 0.0),
                self.drift_gain * size.1 * drift.reach.1 * wave(drift.period.1, 1.3),
            )
        });
        (self.offset.0 + dx, self.offset.1 + dy)
    }

    /// Whether the view is in its place, or so close that nobody would tell.
    fn settled(&self) -> bool {
        self.offset.0.abs() < 0.5 && self.offset.1.abs() < 0.5 && (self.zoom - 1.0).abs() < 0.002
    }

    /// Lets the drift in after a while of calm, and out as soon as someone plays.
    fn breathe(&mut self, input: LookInput, frame_ms: f64, seconds: f32) {
        let Some(drift) = self.config.drift else {
            return;
        };
        let calm = input.idle && !input.pan_held && !input.zoom_held && self.settled();
        self.quiet_ms = if calm { self.quiet_ms + frame_ms } else { 0.0 };
        let (target, fade) = if self.quiet_ms >= drift.after_ms {
            (1.0, drift.fade.0)
        } else {
            (0.0, drift.fade.1)
        };
        let reach = (seconds / fade).min(1.0);
        let eased = self.drift_gain + (target - self.drift_gain) * reach;
        if target == 0.0 && eased < 0.01 {
            (self.drift_gain, self.drift_clock) = (0.0, 0.0);
        } else {
            self.drift_gain = eased;
            self.drift_clock += seconds;
        }
    }

    /// Moves the view `frame_ms` on a screen of `size` pixels.
    pub fn step(&mut self, input: LookInput, frame_ms: f64, size: (f32, f32)) {
        let config = self.config;
        let seconds = (frame_ms as f32 / 1000.0).clamp(0.0, LONGEST_FRAME);
        let per_second = |moved: f32, most: f32| {
            if seconds > 0.0 {
                (moved / seconds).clamp(-most, most)
            } else {
                0.0
            }
        };
        self.breathe(input, frame_ms, seconds);
        if input.pan_held {
            let limit = (size.0 * config.reach, size.1 * config.reach);
            let before = self.offset;
            self.offset = (
                (before.0 + input.pan.0).clamp(-limit.0, limit.0),
                (before.1 + input.pan.1).clamp(-limit.1, limit.1),
            );
            self.velocity = (
                per_second(self.offset.0 - before.0, config.fling),
                per_second(self.offset.1 - before.1, config.fling),
            );
        } else {
            let back = |x, v| config.pull((x, v), 0.0, seconds, REST.0, config.damping.0);
            (self.offset.0, self.velocity.0) = back(self.offset.0, self.velocity.0);
            (self.offset.1, self.velocity.1) = back(self.offset.1, self.velocity.1);
        }
        if input.zoom_held {
            let before = self.zoom;
            self.zoom = (before * input.zoom_factor).clamp(config.zoom.0, config.zoom.1);
            self.zoom_velocity = per_second(self.zoom - before, config.zoom_fling);
        } else {
            let at = (self.zoom, self.zoom_velocity);
            (self.zoom, self.zoom_velocity) =
                config.pull(at, 1.0, seconds, REST.1, config.damping.1);
        }
    }
}

impl Default for CameraLook {
    fn default() -> Self {
        Self::with_config(LookConfig::DEFAULT)
    }
}

#[cfg(test)]
#[path = "look.test.rs"]
mod tests;
