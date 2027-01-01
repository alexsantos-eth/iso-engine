use iso_engine_core::actors::column_of;
use iso_engine_core::projection::{GridPoint, ProjectionConfig};
use iso_engine_core::scene_order::DrawKey;
use macroquad::prelude::*;

/// The lowest depth the map can hold, as a share of the screen's height from its top.
pub const DEPTH_MIN: f32 = -1.0;

/// How much depth the map spans above [`DEPTH_MIN`]: what stands far below the screen still counts.
pub const DEPTH_SPAN: f32 = 3.0;

/// What is in focus, and how much the rest blurs. Distances are shares of the screen's height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DepthConfig {
    /// Half the height of the band around the subject that is perfectly sharp.
    pub focal_half_height: f32,
    /// How far past that band the blur takes to be complete.
    pub transition: f32,
    /// Radius of the complete blur.
    pub max_blur: f32,
    /// The complete blur is never smaller than this, in pixels.
    pub min_blur_px: f32,
    /// Size of the depth map, as a share of the scene's.
    pub map_scale: f32,
    /// How much nearer something must be to cover a light, in tiles.
    pub cover_tiles: f64,
}

impl DepthConfig {
    /// A wide sharp band and a long, gentle blur.
    pub const DEFAULT: Self = Self {
        focal_half_height: 0.20,
        transition: 0.34,
        max_blur: 0.009,
        min_blur_px: 4.0,
        map_scale: 0.5,
        cover_tiles: 0.2,
    };

    /// The radius of the complete blur, in pixels, for a scene `height` pixels tall.
    pub fn blur_radius(&self, height: f32) -> f32 {
        (self.max_blur * height).max(self.min_blur_px)
    }
}

impl Default for DepthConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// How something that is drawn sits in depth, so that it blurs as one thing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Focus {
    /// It stands on its cell: all of it is as far as the cell.
    Standing,
    /// It is a strip of something that covers several cells, all of it at `depth`, as in `DrawKey::depth`.
    Spanning {
        /// The depth of the whole thing.
        depth: f64,
    },
    /// It is the subject of the picture, which never blurs.
    Subject,
    /// It is a block of ground whose top is at the level `top`: each pixel is as far as the ground it shows.
    Surface {
        /// The level of its top, in blocks.
        top: f64,
    },
}

/// Packs a depth into two bytes, high byte first, held to the map's range.
pub fn encode_depth(depth: f32) -> [u8; 2] {
    let share = ((depth - DEPTH_MIN) / DEPTH_SPAN).clamp(0.0, 1.0);
    let code = (share * 65535.0).round() as u16;
    code.to_be_bytes()
}

/// What one frame's projection says about depth: where the ground of the camera's level sits on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DepthFrame {
    ground_origin: f64,
    elevation_step: f64,
    level: f64,
    tile_height: f64,
    height: f32,
    focus: f32,
    haze_focus: f32,
    cover: f64,
}

impl DepthFrame {
    /// The frame of `projection`, looking at `level` with `feet` in focus, on a screen `height` pixels tall.
    pub fn new(projection: ProjectionConfig, level: f64, height: f32, feet: GridPoint) -> Self {
        let elevation_step = projection
            .elevation_step
            .unwrap_or(projection.tile_height / 2.0);
        let ground_origin = projection.origin_y - level * elevation_step;
        let height = height.max(1.0);
        let column = column_of(GridPoint {
            x: feet.x - 0.5,
            y: feet.y - 0.5,
        });
        let glide = ground_origin - (feet.x + feet.y) * (projection.tile_height / 2.0);
        let feet = ground_origin
            - ((f64::from(column.x) + 0.5) + (f64::from(column.y) + 0.5))
                * (projection.tile_height / 2.0);
        Self {
            ground_origin,
            elevation_step,
            level,
            tile_height: projection.tile_height,
            height,
            focus: feet as f32 / height,
            haze_focus: glide as f32 / height,
            cover: DepthConfig::DEFAULT.cover_tiles,
        }
    }

    /// The same frame, with the tolerance of `config`.
    pub fn with_config(self, config: &DepthConfig) -> Self {
        Self {
            cover: config.cover_tiles,
            ..self
        }
    }

    /// The depth of the subject's feet, which the focal band is centred on.
    pub fn focus(&self) -> f32 {
        self.focus
    }

    /// The depth of the subject's exact feet, not rounded to a column: the haze is measured from it.
    pub fn haze_focus(&self) -> f32 {
        self.haze_focus
    }

    /// The screen's height in pixels, which depths are a share of.
    pub fn height(&self) -> f32 {
        self.height
    }

    /// How much nearer than a pixel the depth map may read before the light on it counts as covered.
    pub fn tolerance(&self) -> f32 {
        (self.tile_height * self.cover) as f32 / self.height
    }

    /// Where a draw sorted by `key` sits in depth, read as `focus` says.
    pub fn stamp(&self, key: DrawKey, focus: Focus) -> DepthStamp {
        let at = |pixels: f64| ((self.ground_origin + pixels) / f64::from(self.height)) as f32;
        match focus {
            Focus::Standing | Focus::Subject => {
                let depth = at(key.depth);
                DepthStamp {
                    least: depth,
                    most: depth,
                    lift: 0.0,
                    sharp: focus == Focus::Subject,
                }
            }
            Focus::Spanning { depth } => {
                let depth = at(depth);
                DepthStamp {
                    least: depth,
                    most: depth,
                    lift: 0.0,
                    sharp: false,
                }
            }
            Focus::Surface { top } => DepthStamp {
                least: at(key.depth),
                most: at(key.depth + self.tile_height),
                lift: ((top - self.level) * self.elevation_step) as f32,
                sharp: false,
            },
        }
    }
}

/// The depth a draw writes: `pixel_y + lift` as a share of the screen, held between `least` and `most`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DepthStamp {
    /// The farthest it can read.
    pub least: f32,
    /// The nearest it can read.
    pub most: f32,
    /// Pixels added to the height of each pixel: what the ground was raised by.
    pub lift: f32,
    sharp: bool,
}

impl DepthStamp {
    /// Lays the stamp over `vertex`: the two bounds in its colour, the lift in `normal.x`, and the sharp flag.
    pub fn over(&self, vertex: &mut Vertex) {
        let [a, b] = encode_depth(self.least);
        let [c, d] = encode_depth(self.most);
        vertex.color = [a, b, c, d];
        vertex.normal = vec4(self.lift, f32::from(self.sharp), 0.0, 0.0);
    }
}

#[cfg(test)]
#[path = "depth.test.rs"]
mod tests;
