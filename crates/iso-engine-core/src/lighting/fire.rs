use super::ShadowProjection;

/// How far a fire's light reaches over the ground, in tiles. Beyond it nothing is shaded.
pub const FIRE_SHADOW_REACH: f64 = 3.6;

/// How a fire lays shadows: how far it reaches and how long they run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireShadowConfig {
    /// How far a fire's light reaches over the ground, in tiles.
    pub reach: f64,
    /// Closest a caster is treated as being, in tiles: any nearer and its shadow blows up.
    pub min_distance: f64,
    /// How long shadows run: the numerator of `length / (distance + softening)`.
    pub length: f64,
    /// Tiles added to the distance, so the length does not spike next to the fire.
    pub softening: f64,
    /// The shortest a shadow runs per tile of height, in tiles.
    pub min_stretch: f64,
    /// The longest a shadow runs per tile of height, in tiles.
    pub max_stretch: f64,
    /// Radians a direction is rounded to, so a stamp can be reused; about 3°.
    pub angle_step: f64,
    /// Ground length a stretch is rounded to.
    pub stretch_step: f64,
    /// How sharply the shadow fades towards the reach; higher keeps it dark for longer.
    pub falloff: f64,
}

impl FireShadowConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        reach: FIRE_SHADOW_REACH,
        min_distance: 0.7,
        length: 2.2,
        softening: 0.6,
        min_stretch: 0.35,
        max_stretch: 1.5,
        angle_step: 0.052,
        stretch_step: 0.1,
        falloff: 1.8,
    };
}

impl Default for FireShadowConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// How a fire at `fire` (cell-centre tiles) lays the shadow of a caster standing at `foot`.
pub fn fire_projection(foot: (f64, f64), fire: (f64, f64)) -> Option<ShadowProjection> {
    FireShadowConfig::DEFAULT.projection(foot, fire)
}

impl FireShadowConfig {
    /// How a fire at `fire` (cell-centre tiles) lays the shadow of a caster standing at `foot`.
    pub fn projection(&self, foot: (f64, f64), fire: (f64, f64)) -> Option<ShadowProjection> {
        let (dx, dy) = (foot.0 - fire.0, foot.1 - fire.1);
        let distance = dx.hypot(dy);
        if distance >= self.reach {
            return None;
        }
        let distance = distance.max(self.min_distance);
        let angle = if dx == 0.0 && dy == 0.0 {
            0.0
        } else {
            dy.atan2(dx)
        };
        let angle = (angle / self.angle_step).round() * self.angle_step;
        let stretch =
            (self.length / (distance + self.softening)).clamp(self.min_stretch, self.max_stretch);
        let stretch = (stretch / self.stretch_step).round() * self.stretch_step;
        Some(ShadowProjection {
            dir_x: angle.cos(),
            dir_y: angle.sin(),
            stretch,
            alpha: 1.0,
        })
    }

    /// How dark the shadow is at `distance` tiles from the fire, `0.0..=1.0`: full over the inner half.
    pub fn strength(&self, distance: f64) -> f64 {
        let t = ((1.0 - distance / self.reach) * self.falloff).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}

/// How dark a fire's shadow is at `distance` tiles from the fire, `0.0..=1.0`: full over the inner half.
pub fn fire_shadow_strength(distance: f64) -> f64 {
    FireShadowConfig::DEFAULT.strength(distance)
}

#[cfg(test)]
#[path = "fire.test.rs"]
mod tests;
