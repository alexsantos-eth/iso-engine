use super::{PhaseLight, lift_reach};
use crate::projection::{GridPoint, ProjectionConfig, ScreenPoint, project_grid_point};

/// A soft round shadow under a body, as an ellipse on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoundShadow {
    /// Its middle.
    pub centre: ScreenPoint,
    /// Its width before it is sheared, in pixels.
    pub width: f64,
    /// Its height before it is sheared, in pixels.
    pub height: f64,
    /// How dark it is.
    pub alpha: f32,
    /// How it leans away from the sun.
    pub shear: [[f64; 2]; 2],
}

impl RoundShadow {
    /// The same shadow for a body `scale` times as big.
    pub fn scaled(self, scale: f64) -> Self {
        Self {
            width: self.width * scale,
            height: self.height * scale,
            ..self
        }
    }
}

/// The size and darkness of round shadows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoundShadowConfig {
    /// Width and height on the ground, in widths of a tile.
    pub size: (f64, f64),
    /// What its width and height lose when the body is high up.
    pub shrink: (f64, f64),
    /// How dark it is on the ground, under a light of `reference` opacity.
    pub alpha: f64,
    /// What its darkness loses when the body is high up.
    pub alpha_fade: f64,
    /// The opacity of the light that gives it exactly `alpha`.
    pub reference: f64,
    /// Blocks over the ground at which a body counts as high up.
    pub high: f64,
    /// How much of the stretch of the sun's shadows it takes.
    pub stretch: f64,
}

impl RoundShadowConfig {
    /// A small shadow under the feet of someone a third of a tile wide.
    pub const DEFAULT: Self = Self {
        size: (0.30, 0.125),
        shrink: (0.1, 0.04),
        alpha: 0.28,
        alpha_fade: 0.14,
        reference: 0.34,
        high: 3.0,
        stretch: 0.3,
    };
}

impl Default for RoundShadowConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Where the shadows of `light` fall on the screen, as a unit vector, and the pixels a tile measures that way.
pub fn shadow_direction(light: PhaseLight, projection: ProjectionConfig) -> (f64, f64, f64) {
    let origin = project_grid_point(GridPoint { x: 0.0, y: 0.0 }, projection);
    let toward = project_grid_point(
        GridPoint {
            x: light.shadow.dir_x,
            y: light.shadow.dir_y,
        },
        projection,
    );
    let across = toward.x - origin.x;
    let down = toward.y - origin.y;
    let length = across.hypot(down);
    if length == 0.0 {
        return (1.0, 0.0, 1.0);
    }
    (across / length, down / length, length)
}

/// The shear that stretches a circle of the ground along the shadows of `light`, by `share` of their stretch.
fn ground_shear(light: PhaseLight, share: f64, projection: ProjectionConfig) -> [[f64; 2]; 2] {
    let across = projection.tile_width / 2.0;
    let down = projection.tile_height / 2.0;
    let (wx, wy) = (light.shadow.dir_x, light.shadow.dir_y);
    let stretch = 1.0 + (light.shadow.stretch - 1.0) * share;
    let s = stretch - 1.0;
    let t = [
        [1.0 + s * wx * wx, s * wx * wy],
        [s * wx * wy, 1.0 + s * wy * wy],
    ];
    let det = -2.0 * across * down;
    let inverse_p = [[-down / det, across / det], [down / det, across / det]];
    let p = [[across, -across], [-down, -down]];
    let pt = [
        [
            p[0][0] * t[0][0] + p[0][1] * t[1][0],
            p[0][0] * t[0][1] + p[0][1] * t[1][1],
        ],
        [
            p[1][0] * t[0][0] + p[1][1] * t[1][0],
            p[1][0] * t[0][1] + p[1][1] * t[1][1],
        ],
    ];
    [
        [
            pt[0][0] * inverse_p[0][0] + pt[0][1] * inverse_p[1][0],
            pt[0][0] * inverse_p[0][1] + pt[0][1] * inverse_p[1][1],
        ],
        [
            pt[1][0] * inverse_p[0][0] + pt[1][1] * inverse_p[1][0],
            pt[1][0] * inverse_p[0][1] + pt[1][1] * inverse_p[1][1],
        ],
    ]
}

/// The round shadow of a body `height` blocks over the point `ground` of the screen.
pub fn round_shadow(
    ground: ScreenPoint,
    height: f64,
    projection: ProjectionConfig,
    light: PhaseLight,
) -> RoundShadow {
    RoundShadowConfig::DEFAULT.shadow(ground, height, projection, light)
}

impl RoundShadowConfig {
    /// The round shadow of a body `height` blocks over the point `ground` of the screen.
    pub fn shadow(
        &self,
        ground: ScreenPoint,
        height: f64,
        projection: ProjectionConfig,
        light: PhaseLight,
    ) -> RoundShadow {
        let rise = height.max(0.0);
        let air = (rise / self.high).clamp(0.0, 1.0);
        let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
        let (ux, uy, px) = shadow_direction(light, projection);
        let away = lift_reach(&light.shadow, rise, projection.tile_width, box_height) * px;
        RoundShadow {
            centre: ScreenPoint {
                x: ground.x + ux * away,
                y: ground.y + uy * away,
            },
            width: projection.tile_width * (self.size.0 - air * self.shrink.0),
            height: projection.tile_width * (self.size.1 - air * self.shrink.1),
            alpha: ((self.alpha - air * self.alpha_fade) * (light.opacity() / self.reference))
                .max(0.0) as f32,
            shear: ground_shear(light, self.stretch, projection),
        }
    }
}

#[cfg(test)]
#[path = "round.test.rs"]
mod tests;
