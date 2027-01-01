use std::collections::VecDeque;

/// Points of a wake: the swimmer and the trail behind.
pub const WAKE_POINTS: usize = 6;

/// The weakest a point of the wake is, so that the shader still joins it to the next.
const MIN_STRENGTH: f32 = 0.001;

/// How a body stirs the water it swims in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WakeConfig {
    /// How long a stretch of wake lasts, in milliseconds.
    pub life_ms: f32,
    /// Columns the swimmer moves before the wake leaves another point behind.
    pub spacing: f32,
    /// Speed at which the wake is at its fullest, in columns per second.
    pub full_speed: f32,
    /// Strength of the ring around a swimmer who floats still, from 0 to 1.
    pub still: f32,
    /// How long that ring takes to fade once the swimmer leaves the water, in milliseconds.
    pub fade_ms: f32,
    /// Columns the wake is moved towards the camera.
    pub near: f32,
    /// Columns behind the swimmer it starts.
    pub behind: f32,
    /// Share of that distance kept when swimming across the screen.
    pub across: f32,
}

impl WakeConfig {
    /// The wake of someone who swims a little over three columns per second.
    pub const DEFAULT: Self = Self {
        life_ms: 3200.0,
        spacing: 0.42,
        full_speed: 3.5,
        still: 0.35,
        fade_ms: 400.0,
        near: 0.15,
        behind: 0.2,
        across: 0.4,
    };
}

impl Default for WakeConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// One point the wake has left behind.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Trail {
    x: f32,
    y: f32,
    power: f32,
    age_ms: f32,
}

/// The swell and foam a swimmer stirs up: a ring around it and the trail it leaves.
#[derive(Clone, Debug, Default)]
pub struct Wake {
    config: WakeConfig,
    head: Option<(f32, f32)>,
    heading: (f32, f32),
    head_power: f32,
    last: Option<(f32, f32)>,
    /// How far the swimmer is towards dropping the next trail point, `0..1`.
    progress: f32,
    trail: VecDeque<Trail>,
}

impl Wake {
    /// Still water, to be stirred as `config` says.
    pub fn with_config(config: WakeConfig) -> Self {
        Self {
            config,
            ..Self::default()
        }
    }

    /// Moves the wake on by `frame_ms`; `swimmer` is where the body swims, in columns, or `None` out of the water.
    pub fn advance(&mut self, frame_ms: f32, swimmer: Option<(f32, f32)>) {
        let swimmer = swimmer.map(|(x, y)| (x - self.config.near, y - self.config.near));
        for point in &mut self.trail {
            point.age_ms += frame_ms;
        }
        while self
            .trail
            .front()
            .is_some_and(|p| p.age_ms >= self.config.life_ms)
        {
            self.trail.pop_front();
        }
        let Some((x, y)) = swimmer else {
            self.last = None;
            self.progress = 0.0;
            self.head_power = (self.head_power - frame_ms * (1.0 / self.config.fade_ms)).max(0.0);
            if self.head_power == 0.0 {
                self.head = None;
            }
            return;
        };
        let speed = self
            .head
            .filter(|_| frame_ms > 0.0)
            .map_or(0.0, |(hx, hy)| (x - hx).hypot(y - hy) / frame_ms * 1000.0);
        let swimming = (speed / self.config.full_speed).clamp(0.0, 1.0);
        let target = self.config.still + (1.0 - self.config.still) * swimming;
        self.head_power += (target - self.head_power) * 0.2;
        if let Some((hx, hy)) = self.head {
            let (dx, dy) = (x - hx, y - hy);
            let length = dx.hypot(dy);
            if length > 1e-4 {
                let (nx, ny) = (
                    self.heading.0 * 0.9 + dx / length * 0.1,
                    self.heading.1 * 0.9 + dy / length * 0.1,
                );
                let norm = nx.hypot(ny).max(1e-4);
                self.heading = (nx / norm, ny / norm);
            }
        }
        self.head = Some((x, y));
        let (back_x, back_y) = self.behind();
        let (x, y) = (x - back_x, y - back_y);
        let from = *self.last.get_or_insert((x, y));
        self.progress = ((x - from.0).hypot(y - from.1) / self.config.spacing).min(1.0);
        if (x - from.0).hypot(y - from.1) >= self.config.spacing {
            self.last = Some((x, y));
            self.progress = 0.0;
            self.trail.push_back(Trail {
                x,
                y,
                power: self.head_power,
                age_ms: 0.0,
            });
            while self.trail.len() > WAKE_POINTS {
                self.trail.pop_front();
            }
        }
    }

    /// How far behind the swimmer the wake starts, in world cells.
    fn behind(&self) -> (f32, f32) {
        let (x, y) = (
            self.heading.0 * self.config.behind,
            self.heading.1 * self.config.behind,
        );
        let (depth, across) = ((x + y) / 2.0, (x - y) / 2.0 * self.config.across);
        (depth + across, depth - across)
    }

    /// The points for a shader, `(x, y, strength, age)` each: first the swimmer and then the trail, newest first.
    pub fn points(&self) -> [[f32; 4]; WAKE_POINTS] {
        let mut out = [[0.0; 4]; WAKE_POINTS];
        if let Some((x, y)) = self.head {
            let (back_x, back_y) = self.behind();
            let (x, y) = (x - back_x, y - back_y);
            out[0] = [x, y, self.head_power, 0.0];
        }
        let last = (WAKE_POINTS - 2) as f32;
        for (at, (slot, point)) in out[1..].iter_mut().zip(self.trail.iter().rev()).enumerate() {
            let left = 1.0 - point.age_ms / self.config.life_ms;
            let taper = (1.0 - (at as f32 + self.progress) / last).max(0.0);
            *slot = [
                point.x,
                point.y,
                (point.power * left * left.sqrt() * taper).max(MIN_STRENGTH),
                1.0 - left,
            ];
        }
        out
    }
}

#[cfg(test)]
#[path = "wake.test.rs"]
mod tests;
