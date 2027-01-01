use super::{ShadowProjection, lift_reach, silhouette_matrix};
use crate::grid::WorldCoord;
use crate::projection::{GridPoint, ProjectionConfig, project_block};

/// A corner of a polygon: two coordinates and where it reads the drawing.
type Corner = [f64; 4];

/// How the shadow of a drawing is laid on uneven ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SilhouetteConfig {
    /// Tiles between the points where the ground is looked at on the way to the sun.
    pub ray_step: f64,
    /// Blocks a column has to stand over the light before it is in its way.
    pub ray_slack: f64,
    /// Tiles around the shadow where ground at other levels is looked for.
    pub level_margin: i32,
}

impl SilhouetteConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        ray_step: 0.25,
        ray_slack: 0.05,
        level_margin: 3,
    };
}

impl Default for SilhouetteConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The body that casts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SilhouetteCaster {
    /// The corners of its drawing on the screen: top left, top right, bottom right and bottom left.
    pub quad: [(f64, f64); 4],
    /// Where its feet are on the screen.
    pub feet: (f64, f64),
    /// Where its feet are in the world, in tiles; the middle of a cell is at a half.
    pub foot: (f64, f64),
    /// How high its feet are, in blocks.
    pub elevation: f64,
}

/// What of the shadow lands on one cell.
#[derive(Clone, Debug, PartialEq)]
pub struct SilhouettePiece {
    /// The cell.
    pub cell: WorldCoord,
    /// The level of its top.
    pub level: i32,
    /// The corners of the piece in the world, in tiles. It is convex.
    pub world: Vec<(f64, f64)>,
    /// The same corners on the screen.
    pub points: Vec<(f64, f64)>,
    /// Where each corner reads the drawing, in `[0, 1]`.
    pub uv: Vec<(f64, f64)>,
}

/// The pieces of the caster's shadow: its drawing mapped onto the plane of each level of ground near it.
pub fn silhouette_pieces(
    caster: &SilhouetteCaster,
    light: &ShadowProjection,
    projection: ProjectionConfig,
    level_at: impl Fn(i32, i32) -> Option<i32>,
) -> Vec<SilhouettePiece> {
    silhouette_pieces_with(
        SilhouetteConfig::DEFAULT,
        caster,
        light,
        projection,
        level_at,
    )
}

/// [`silhouette_pieces`] with the detail of `config`.
pub fn silhouette_pieces_with(
    config: SilhouetteConfig,
    caster: &SilhouetteCaster,
    light: &ShadowProjection,
    projection: ProjectionConfig,
    level_at: impl Fn(i32, i32) -> Option<i32>,
) -> Vec<SilhouettePiece> {
    let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
    let tile_width = projection.tile_width;
    let rel = corners_relative(caster);
    let own = silhouette_matrix(light, caster.foot, caster.elevation, tile_width, box_height);
    let (low, high) = bounds(rel.iter().map(|c| own.apply((c[0], c[1]))));
    let around = |from: f64, to: f64| {
        (
            from.floor() as i32 - config.level_margin,
            to.ceil() as i32 + config.level_margin,
        )
    };
    let (x_from, x_to) = around(low.0, high.0);
    let (y_from, y_to) = around(low.1, high.1);
    let mut levels: Vec<i32> = Vec::new();
    for x in x_from..=x_to {
        for y in y_from..=y_to {
            if let Some(level) = level_at(x, y)
                && !levels.contains(&level)
            {
                levels.push(level);
            }
        }
    }
    let per_block = lift_reach(light, 1.0, tile_width, box_height);
    let mut pieces = Vec::new();
    for level in levels {
        let lift = caster.elevation - f64::from(level);
        let matrix = silhouette_matrix(light, caster.foot, lift, tile_width, box_height);
        let above = lift * box_height;
        let kept = clip(&rel, |c| above - c[1]);
        if kept.len() < 3 {
            continue;
        }
        let world: Vec<Corner> = kept
            .iter()
            .map(|c| {
                let (x, y) = matrix.apply((c[0], c[1]));
                [x, y, c[2], c[3]]
            })
            .collect();
        let (low, high) = bounds(world.iter().map(|c| (c[0], c[1])));
        for x in low.0.floor() as i32..=high.0.floor() as i32 {
            for y in low.1.floor() as i32..=high.1.floor() as i32 {
                if level_at(x, y) != Some(level) {
                    continue;
                }
                let Some(piece) = cell_piece(&world, (x, y)) else {
                    continue;
                };
                let centre = centroid(&piece);
                if occluded(
                    centre,
                    f64::from(level),
                    caster.foot,
                    (light, per_block),
                    config,
                    &level_at,
                ) {
                    continue;
                }
                let points = piece
                    .iter()
                    .map(|c| {
                        let at = project_block(
                            GridPoint { x: c[0], y: c[1] },
                            f64::from(level),
                            projection,
                        );
                        (at.screen_x, at.screen_y)
                    })
                    .collect();
                pieces.push(SilhouettePiece {
                    cell: WorldCoord { x, y },
                    level,
                    world: piece.iter().map(|c| (c[0], c[1])).collect(),
                    points,
                    uv: piece.iter().map(|c| (c[2], c[3])).collect(),
                });
            }
        }
    }
    pieces
}

/// The drawing's corners relative to the feet, with the uv each reads.
fn corners_relative(caster: &SilhouetteCaster) -> Vec<Corner> {
    const UV: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    caster
        .quad
        .iter()
        .zip(UV)
        .map(|(corner, uv)| {
            [
                corner.0 - caster.feet.0,
                corner.1 - caster.feet.1,
                uv.0,
                uv.1,
            ]
        })
        .collect()
}

/// The part of `polygon` that lies on one cell.
fn cell_piece(polygon: &[Corner], cell: (i32, i32)) -> Option<Vec<Corner>> {
    let (x, y) = (f64::from(cell.0), f64::from(cell.1));
    let mut piece = clip(polygon, |c| c[0] - x);
    piece = clip(&piece, |c| x + 1.0 - c[0]);
    piece = clip(&piece, |c| c[1] - y);
    piece = clip(&piece, |c| y + 1.0 - c[1]);
    (piece.len() >= 3 && area(&piece) > 1e-6).then_some(piece)
}

/// Whether a column between the sun and `point`, lying on a plane at `level`, stands in the way of the ray.
fn occluded(
    point: (f64, f64),
    level: f64,
    foot: (f64, f64),
    (light, per_block): (&ShadowProjection, f64),
    config: SilhouetteConfig,
    level_at: &impl Fn(i32, i32) -> Option<i32>,
) -> bool {
    let along = (point.0 - foot.0) * light.dir_x + (point.1 - foot.1) * light.dir_y;
    if per_block <= 0.0 || config.ray_step <= 0.0 {
        return false;
    }
    let mut distance = config.ray_step;
    while distance < along {
        let at = (
            point.0 - light.dir_x * distance,
            point.1 - light.dir_y * distance,
        );
        if let Some(column) = level_at(at.0.floor() as i32, at.1.floor() as i32)
            && f64::from(column) > level + distance / per_block + config.ray_slack
        {
            return true;
        }
        distance += config.ray_step;
    }
    false
}

/// Keeps the part of the convex `polygon` where `inside` is not negative, interpolating the whole corner.
fn clip(polygon: &[Corner], inside: impl Fn(&Corner) -> f64) -> Vec<Corner> {
    let mut out = Vec::with_capacity(polygon.len() + 1);
    for index in 0..polygon.len() {
        let current = polygon[index];
        let previous = polygon[(index + polygon.len() - 1) % polygon.len()];
        let (now, before) = (inside(&current), inside(&previous));
        if (now >= 0.0) != (before >= 0.0) {
            let t = before / (before - now);
            out.push(std::array::from_fn(|i| {
                previous[i] + (current[i] - previous[i]) * t
            }));
        }
        if now >= 0.0 {
            out.push(current);
        }
    }
    out
}

fn bounds(points: impl Iterator<Item = (f64, f64)>) -> ((f64, f64), (f64, f64)) {
    points.fold(
        (
            (f64::INFINITY, f64::INFINITY),
            (f64::NEG_INFINITY, f64::NEG_INFINITY),
        ),
        |(low, high), p| {
            (
                (low.0.min(p.0), low.1.min(p.1)),
                (high.0.max(p.0), high.1.max(p.1)),
            )
        },
    )
}

fn centroid(polygon: &[Corner]) -> (f64, f64) {
    let n = polygon.len() as f64;
    (
        polygon.iter().map(|c| c[0]).sum::<f64>() / n,
        polygon.iter().map(|c| c[1]).sum::<f64>() / n,
    )
}

fn area(polygon: &[Corner]) -> f64 {
    let twice: f64 = (0..polygon.len())
        .map(|i| {
            let (a, b) = (polygon[i], polygon[(i + 1) % polygon.len()]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum();
    twice.abs() / 2.0
}

#[cfg(test)]
#[path = "silhouette.test.rs"]
mod tests;
