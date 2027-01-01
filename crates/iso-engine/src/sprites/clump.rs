use iso_engine_core::projection::VoxelFaces;
use macroquad::prelude::Color;

/// The shape of the particles: round blobs, and clouds made of lobes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClumpConfig {
    /// Corners round the rim of a blob.
    pub segments: usize,
    /// Corners round the rim of a cloud, enough to follow its lobes.
    pub cloud_segments: usize,
    /// How many different clouds the seeds choose from.
    pub clouds: u32,
    /// Where the inner ring is, as a share of the radius of the rim.
    pub inner: f32,
    /// Where the solid body of a cloud ends; from there it fades out to its rim.
    pub cloud_body: f32,
    /// How far the lit point is from the middle, as a share of the radius; negative is left and up.
    pub highlight: (f32, f32),
}

impl ClumpConfig {
    /// The engine's shapes.
    pub const DEFAULT: Self = Self {
        segments: 10,
        cloud_segments: 18,
        clouds: 32,
        inner: 0.55,
        cloud_body: 0.84,
        highlight: (-0.18, -0.3),
    };
}

impl Default for ClumpConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Every shape a particle can take, grown once and stretched over each one.
pub(super) struct Clumps {
    blob: Blob,
    /// The plain cloud first, and then one for each seed.
    clouds: Vec<Blob>,
}

impl Clumps {
    /// Grows the shapes `config` describes.
    pub(super) fn new(config: ClumpConfig) -> Self {
        let mut clouds = vec![shape(&config, config.cloud_segments, &cloud_radius, true)];
        clouds.extend((1..=config.clouds).map(|seed| {
            let lobes = lobes_for(seed);
            let reach = |angle| reach_of(&lobes, angle);
            shape(&config, config.cloud_segments, &reach, true)
        }));
        Self {
            blob: shape(&config, config.segments, &|_| 1.0, false),
            clouds,
        }
    }

    /// The blob that fills the box `faces` outlines: an ellipse as wide and tall as the voxel.
    pub(super) fn blob(&self, faces: &VoxelFaces) -> Blob {
        fit(&self.blob, faces)
    }

    /// A cloud in the same box, of the shape `seed` picks; 0 is the plain one.
    pub(super) fn cloud(&self, faces: &VoxelFaces, seed: u32) -> Blob {
        let grown = self.clouds.len() as u32 - 1;
        let index = if seed == 0 || grown == 0 {
            0
        } else {
            1 + (seed - 1) % grown
        };
        fit(&self.clouds[index as usize], faces)
    }
}

/// One corner of a blob: where it is, and how much it faces each of the box's three faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Corner {
    /// Its place on the screen.
    pub(super) at: (f32, f32),
    /// Shares of the top, the left and the right face; they add up to 1.
    pub(super) weights: [f32; 3],
    /// How much of the colour's alpha it keeps: 1 inside, 0 on a cloud's soft rim.
    pub(super) solid: f32,
}

/// A blob's corners and the triangles between them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Blob {
    /// Its corners: the middle and then each ring.
    pub(super) corners: Vec<Corner>,
    /// Three corners for each triangle.
    pub(super) indices: Vec<u16>,
}

/// How much of the three faces a point `(across, down)` of the blob (each in `-1..=1`) shows: the top up high.
fn weights(across: f32, down: f32) -> [f32; 3] {
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let top = smooth(((0.15 - down) / 1.15).clamp(0.0, 1.0));
    let right = (1.0 - top) * (0.5 + 0.5 * across).clamp(0.0, 1.0);
    [top, 1.0 - top - right, right]
}

/// The lobes a seed grows: a heavy middle one and four to six around it, the upper ones bigger.
fn lobes_for(seed: u32) -> Vec<(f32, f32, f32)> {
    let mut state = seed.wrapping_mul(0x9E37_79B9) | 1;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as f32 / u32::MAX as f32
    };
    let count = 4 + (next() * 3.0) as usize;
    let mut lobes = vec![(next() * 0.2 - 0.1, next() * 0.2 - 0.05, 0.5 + next() * 0.16)];
    let turn = next() * std::f32::consts::TAU;
    for index in 0..count {
        let angle = turn + std::f32::consts::TAU * (index as f32 + next() * 0.7) / count as f32;
        let far = 0.3 + next() * 0.28;
        let (across, down) = (far * angle.cos(), far * angle.sin());
        let upper = if down < 0.0 { 0.08 } else { -0.04 };
        lobes.push((across, down, 0.34 + next() * 0.2 + upper));
    }
    lobes
}

/// Lobes `(across, down, radius)` of a cloud, in the unit ellipse; each holds the centre.
const LOBES: [(f32, f32, f32); 6] = [
    (0.0, 0.05, 0.62),
    (-0.45, 0.18, 0.52),
    (0.47, 0.2, 0.54),
    (-0.12, -0.36, 0.5),
    (-0.05, 0.4, 0.5),
    (0.26, -0.3, 0.44),
];

/// How far the cloud's outline reaches along `angle`: the farthest edge of any lobe.
fn cloud_radius(angle: f32) -> f32 {
    reach_of(&LOBES, angle)
}

/// The same for any set of `lobes`.
fn reach_of(lobes: &[(f32, f32, f32)], angle: f32) -> f32 {
    let (sin, cos) = angle.sin_cos();
    let mut reach = 0.0_f32;
    for &(across, down, radius) in lobes {
        let along = cos * across + sin * down;
        let room = along * along - (across * across + down * down) + radius * radius;
        if room >= 0.0 {
            reach = reach.max(along + room.sqrt());
        }
    }
    reach
}

/// Fans a middle point and two rings of `segments` corners out to `radius_at(angle)` of a unit box.
fn shape(
    config: &ClumpConfig,
    segments: usize,
    radius_at: &dyn Fn(f32) -> f32,
    soft: bool,
) -> Blob {
    let place = |across: f32, down: f32, solid: f32| Corner {
        at: (across, down),
        weights: weights(across, down),
        solid,
    };
    let body = if soft { config.cloud_body } else { 1.0 };
    let mut rings = vec![(config.inner * body, 1.0), (body, 1.0)];
    if soft {
        rings.push((1.0, 0.0));
    }
    let mut corners = vec![place(config.highlight.0, config.highlight.1, 1.0)];
    for &(ring, solid) in &rings {
        for step in 0..segments {
            let angle = std::f32::consts::TAU * step as f32 / segments as f32;
            let reach = ring * radius_at(angle);
            corners.push(place(reach * angle.cos(), reach * angle.sin(), solid));
        }
    }
    let count = segments as u16;
    let mut indices = Vec::new();
    for step in 0..count {
        let next = (step + 1) % count;
        indices.extend_from_slice(&[0, 1 + step, 1 + next]);
        for ring in 0..rings.len() as u16 - 1 {
            let (inner, inner_next) = (1 + ring * count + step, 1 + ring * count + next);
            let (outer, outer_next) = (inner + count, inner_next + count);
            indices.extend_from_slice(&[inner, outer, outer_next]);
            indices.extend_from_slice(&[inner, outer_next, inner_next]);
        }
    }
    Blob { corners, indices }
}

/// The unit blob stretched over the box `faces` outline.
fn fit(unit: &Blob, faces: &VoxelFaces) -> Blob {
    let points = faces.top.iter().chain(&faces.left).chain(&faces.right);
    let (mut left, mut right) = (f64::MAX, f64::MIN);
    let (mut top, mut bottom) = (f64::MAX, f64::MIN);
    for point in points {
        left = left.min(point.0);
        right = right.max(point.0);
        top = top.min(point.1);
        bottom = bottom.max(point.1);
    }
    let centre = (((left + right) / 2.0) as f32, ((top + bottom) / 2.0) as f32);
    let radius = (((right - left) / 2.0) as f32, ((bottom - top) / 2.0) as f32);
    Blob {
        corners: unit
            .corners
            .iter()
            .map(|corner| Corner {
                at: (
                    centre.0 + corner.at.0 * radius.0,
                    centre.1 + corner.at.1 * radius.1,
                ),
                weights: corner.weights,
                solid: corner.solid,
            })
            .collect(),
        indices: unit.indices.clone(),
    }
}

/// A corner's colour when nothing lights it: the three faces' colours mixed by its weights.
pub(super) fn shaded(corner: &Corner, colours: &[Color; 3]) -> Color {
    let mix = |channel: fn(&Color) -> f32| {
        corner
            .weights
            .iter()
            .zip(colours)
            .map(|(weight, colour)| weight * channel(colour))
            .sum::<f32>()
    };
    Color::new(mix(|c| c.r), mix(|c| c.g), mix(|c| c.b), mix(|c| c.a))
}

#[cfg(test)]
#[path = "clump.test.rs"]
mod tests;
