use iso_engine_core::projection::{GridPoint, ProjectionConfig, project_grid_point};

use crate::presentation::PhaseGrade;

/// Something that gives light: a campfire, a torch, a bolt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LampSpot {
    /// Where its middle is along `x`, in columns, as the projection given to `LampConfig::lamps` counts them.
    pub x: f64,
    /// The same along `y`.
    pub y: f64,
    /// The level of the ground under it, in blocks.
    pub ground: f64,
    /// How much light it gives; 1 is a campfire.
    pub light: f32,
    /// It shines without flickering.
    pub steady: bool,
    /// It shines cold, like lightning, and not like fire.
    pub cold: bool,
}

impl LampSpot {
    /// Where in its flicker it starts, from its place, so that two fires do not dance together.
    pub fn phase(&self) -> f64 {
        let hash = (self.x * 12.9898 + self.y * 78.233).sin() * 43758.5453;
        hash - hash.floor()
    }
}

/// The light of a [`LampSpot`] on the screen, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    /// Pixels from the left edge.
    pub x: f32,
    /// Pixels from the top edge.
    pub y: f32,
    /// How bright it is at this instant.
    pub intensity: f32,
    /// How far it reaches over the ground, in tiles.
    pub radius: f32,
    /// It shines cold, like lightning, and not like fire.
    pub cold: bool,
}

impl Lamp {
    /// `lamps` with a `share` of their light; none at all when it is zero.
    pub fn dimmed(lamps: &[Self], share: f32) -> Vec<Self> {
        if share <= 0.0 {
            return Vec::new();
        }
        lamps
            .iter()
            .map(|lamp| Self {
                intensity: lamp.intensity * share,
                ..*lamp
            })
            .collect()
    }
}

/// How lamps shine, and which ones count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LampConfig {
    /// The most lamps at once; the nearest to the middle of the screen win.
    pub max: usize,
    /// How far a campfire lights the ground, in tiles.
    pub radius: f32,
    /// Blocks above the ground the light is at: the middle of the flames.
    pub height: f64,
    /// How much of its light a lamp gives by day, next to the 1 of a dark night.
    pub day: f32,
    /// How fast lamps grow stronger as the tint of the day darkens.
    pub gain: f32,
    /// Strength of all of it: what a lamp gives in a dark night.
    pub strength: f32,
    /// How far off the screen a lamp still counts, in tiles.
    pub margin: f64,
    /// How many tiles before that it starts to fade in, so that none switches on in sight.
    pub fade: f64,
    /// The slow and the fast swing of a flame, as shares of its light.
    pub flicker: (f64, f64),
}

impl LampConfig {
    /// Eight campfires, faint by day.
    pub const DEFAULT: Self = Self {
        max: 8,
        radius: 3.2,
        height: 0.28,
        day: 0.12,
        gain: 1.7,
        strength: 0.3,
        margin: 9.0,
        fade: 4.0,
        flicker: (0.12, 0.08),
    };

    /// How strongly lamps shine under `grade`.
    pub fn response(&self, grade: &PhaseGrade) -> f32 {
        (self.day + (1.0 - grade.luma()) * self.gain).clamp(self.day, 1.0) * self.strength
    }

    /// The flicker of a flame at `time_ms`: two sines of different pace, around 1.
    pub fn flicker(&self, time_ms: f64, phase: f64) -> f32 {
        let t = time_ms / 1000.0;
        let slow = (t * 2.7 * std::f64::consts::TAU / 3.0 + phase * std::f64::consts::TAU).sin();
        let fast = (t * 6.1 + phase * 11.0).sin();
        (1.0 + self.flicker.0 * slow + self.flicker.1 * fast) as f32
    }

    /// The lamps of `spots` on a `screen` in pixels, shining as [`response`](Self::response) says.
    pub fn lamps(
        &self,
        spots: &[LampSpot],
        time_ms: f64,
        projection: ProjectionConfig,
        response: f32,
        screen: (f32, f32),
    ) -> Vec<Lamp> {
        let margin = self.margin * projection.tile_width;
        let fade = self.fade * projection.tile_width;
        let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
        let view = (f64::from(screen.0), f64::from(screen.1));
        let mut lamps: Vec<Lamp> = spots
            .iter()
            .map(|spot| {
                let at = project_grid_point(
                    GridPoint {
                        x: spot.x,
                        y: spot.y,
                    },
                    projection,
                );
                let flick = if spot.steady {
                    1.0
                } else {
                    self.flicker(time_ms, spot.phase())
                };
                let near = edge_fade((at.x, at.y), view, margin, fade);
                Lamp {
                    x: at.x as f32,
                    y: (at.y - (spot.ground + self.height) * box_height) as f32,
                    intensity: response * flick * spot.light * near,
                    radius: self.radius * (0.96 + 0.04 * flick) * spot.light.max(0.0).sqrt(),
                    cold: spot.cold,
                }
            })
            .collect();
        let distance = |lamp: &Lamp| (lamp.x - screen.0 / 2.0).hypot(lamp.y - screen.1 / 2.0);
        lamps.sort_by(|a, b| distance(a).total_cmp(&distance(b)));
        lamps.truncate(self.max);
        lamps
    }
}

impl Default for LampConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// How much of a night `now` is, from 0 when it is as bright as `dusk` to 1 when it is as dark as `night`.
pub fn night_share(now: &PhaseGrade, dusk: &PhaseGrade, night: &PhaseGrade) -> f32 {
    let (dusk, night) = (dusk.luma(), night.luma());
    ((dusk - now.luma()) / (dusk - night)).clamp(0.0, 1.0)
}

/// Whether `point` (screen pixels) is within `margin` pixels of the `screen`.
pub fn near_view(point: (f64, f64), screen: (f64, f64), margin: f64) -> bool {
    point.0 >= -margin
        && point.1 >= -margin
        && point.0 <= screen.0 + margin
        && point.1 <= screen.1 + margin
}

/// How much light a fire at `point` keeps: none `margin` px past the `screen`, all of it `fade` px in.
pub fn edge_fade(point: (f64, f64), screen: (f64, f64), margin: f64, fade: f64) -> f32 {
    let outside = (-point.0)
        .max(point.0 - screen.0)
        .max(-point.1)
        .max(point.1 - screen.1)
        .max(0.0);
    let t = ((margin - outside) / fade).clamp(0.0, 1.0);
    (t * t * (3.0 - 2.0 * t)) as f32
}

#[cfg(test)]
#[path = "lamp.test.rs"]
mod tests;
