use super::config::{DebrisConfig, ModelUnits};
use super::parts::{EntityParts, volume_offset};
use crate::random::RandomStream;

/// One piece in flight: where it stood and how it was thrown.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fragment {
    /// The index of the piece in `EntityParts::parts`.
    pub part: usize,
    /// Columns from the middle of the anchor tile and blocks above its base, where it stood.
    pub start: [f64; 3],
    /// Columns per second along `x` and `y`, and blocks per second up.
    pub velocity: [f64; 3],
}

/// Where a piece is and how it looks at some moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    /// Columns from the middle of the anchor tile, and blocks above its base.
    pub at: [f64; 3],
    /// Share of its size it is drawn at.
    pub scale: f64,
    /// How opaque it is, from 0 to 1.
    pub alpha: f64,
}

/// The middle of the volume of `parts`, in columns from the middle of its anchor tile.
fn middle(units: ModelUnits, parts: &EntityParts) -> (f64, f64) {
    let reach = |tiles: u32| f64::from(tiles.saturating_sub(1)) * units.per_tile / 2.0;
    let point = units.to_grid(reach(parts.tiles[0]), reach(parts.tiles[1]));
    (point.x, point.y)
}

/// Throws every piece of `parts` out from the middle; the same seed breaks it the same way.
pub fn blast(parts: &EntityParts, seed: u64) -> Vec<Fragment> {
    DebrisConfig::DEFAULT.blast(ModelUnits::DEFAULT, parts, seed)
}

impl DebrisConfig {
    /// [`blast`] with these values, for a model measured in `units`.
    pub fn blast(&self, units: ModelUnits, parts: &EntityParts, seed: u64) -> Vec<Fragment> {
        let (mid_x, mid_y) = middle(units, parts);
        let offset = volume_offset(parts.tiles);
        let mut random = RandomStream::new(seed);
        let turn = random.roll();
        let count = parts.parts.len().max(1) as f64;
        parts
            .parts
            .iter()
            .enumerate()
            .map(|(index, part)| {
                let ground = units.to_grid(part.at[0], part.at[1]);
                let height = part.at[2] / units.per_block;
                let (mut across, mut up) = (ground.x - mid_x, ground.y - mid_y);
                let length = across.hypot(up);
                let wander = ((index as f64 + turn) / count) * std::f64::consts::TAU;
                if length < 0.05 {
                    (across, up) = (wander.cos(), wander.sin());
                } else {
                    let skew = (random.roll() - 0.5) * self.scatter;
                    let (sin, cos) = skew.sin_cos();
                    (across, up) = (
                        (across * cos - up * sin) / length,
                        (across * sin + up * cos) / length,
                    );
                }
                let speed = random.between(self.speed);
                let throw = random.between(self.throw) + self.throw_per_block * height;
                Fragment {
                    part: index,
                    start: [ground.x + offset.x, ground.y + offset.y, height],
                    velocity: [across * speed, up * speed, throw],
                }
            })
            .collect()
    }

    /// Seconds a piece flies until it touches the ground, and seconds its bounce lasts.
    fn flights(&self, fragment: &Fragment) -> (f64, f64) {
        let [_, _, height] = fragment.start;
        let throw = fragment.velocity[2];
        let rise = (throw * throw + 2.0 * self.gravity * height).max(0.0);
        let first = (throw + rise.sqrt()) / self.gravity;
        let rebound = (throw - self.gravity * first).abs() * self.bounce;
        (first, 2.0 * rebound / self.gravity)
    }

    /// Seconds from the blast until a piece lies still on flat ground.
    pub fn flight_length(&self, fragment: &Fragment) -> f64 {
        let (first, second) = self.flights(fragment);
        first + second
    }

    /// Where a piece is `t` seconds after the blast on flat ground, as in [`Pose::at`].
    pub fn flight_at(&self, fragment: &Fragment, t: f64) -> [f64; 3] {
        let [x, y, height] = fragment.start;
        let [vx, vy, throw] = fragment.velocity;
        let (first, second) = self.flights(fragment);
        if t < first {
            return [
                x + vx * t,
                y + vy * t,
                height + throw * t - 0.5 * self.gravity * t * t,
            ];
        }
        let lands = [x + vx * first, y + vy * first];
        let rebound = (throw - self.gravity * first).abs() * self.bounce;
        let s = (t - first).min(second);
        [
            lands[0] + vx * self.slide * s,
            lands[1] + vy * self.slide * s,
            (rebound * s - 0.5 * self.gravity * s * s).max(0.0),
        ]
    }

    /// Where a piece ends up lying on flat ground, in columns from the middle of the anchor tile.
    pub fn rest_of(&self, fragment: &Fragment) -> [f64; 2] {
        let (first, second) = self.flights(fragment);
        let [x, y, _] = fragment.start;
        let [vx, vy, _] = fragment.velocity;
        [
            x + vx * first + vx * self.slide * second,
            y + vy * first + vy * self.slide * second,
        ]
    }

    /// How a piece looks `ms` after the blast on flat ground, or `None` once it is gone.
    pub fn pose_at(&self, fragment: &Fragment, ms: f64) -> Option<Pose> {
        let (scale, alpha) = self.look_at(ms)?;
        let at = self.flight_at(fragment, ms / 1000.0);
        Some(Pose { at, scale, alpha })
    }

    /// The size and the opacity of every piece `ms` after the blast, or `None` once they are gone.
    pub fn look_at(&self, ms: f64) -> Option<(f64, f64)> {
        if !(0.0..self.duration_ms).contains(&ms) {
            return None;
        }
        let fade = ((ms - self.fade_at_ms) / (self.duration_ms - self.fade_at_ms)).clamp(0.0, 1.0);
        Some((1.0 - (1.0 - self.min_scale) * fade, 1.0 - fade))
    }
}

#[cfg(test)]
#[path = "blast.test.rs"]
mod tests;
