use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::sprites::GlowQuad;

/// Steps from one tip of a flake to the other.
const FLAKE_STEPS: usize = 6;

/// How the small shapes of light are cut, in pixels of the screen or shares of their own size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlowShapes {
    /// The fewest and the most corners round a dot.
    pub corners: (usize, usize),
    /// Pixels the straight edges of a dot may fall inside its true circle.
    pub slack: f64,
    /// Where the soft rim of a dot ends, as a multiple of its radius.
    pub rim: f64,
    /// Corners round a spot.
    pub spot_corners: usize,
    /// The rings of a spot from the middle out: the share of the radius and the share of the light there.
    pub spot_rings: [(f64, f32); 2],
    /// How thick a star is at its waist, as a share of its reach, and the share of the light there.
    pub star_waist: (f64, f32),
    /// How wide a flake is, as a share of its length, and the least of that it shows when seen on edge.
    pub flake_width: (f64, f64),
}

impl GlowShapes {
    /// Small round dots, wide soft spots and thin stars.
    pub const DEFAULT: Self = Self {
        corners: (8, 22),
        slack: 0.15,
        rim: 1.25,
        spot_corners: 10,
        spot_rings: [(0.5, 0.3), (1.0, 0.0)],
        star_waist: (0.16, 0.8),
        flake_width: (0.3, 0.12),
    };

    /// How many corners a dot `radius` pixels wide needs to look round.
    fn corners_of(&self, radius: f64) -> usize {
        let (fewest, most) = self.corners;
        if radius <= self.slack {
            return fewest;
        }
        let turn = (1.0 - self.slack / radius).acos();
        ((PI / turn).ceil() as usize).clamp(fewest, most)
    }

    /// A dot around `centre`, `radii` wide and tall: solid, with a thin soft rim.
    pub fn dot(&self, centre: (f64, f64), radii: (f64, f64)) -> Vec<GlowQuad> {
        let corners = self.corners_of(radii.0.max(radii.1) * self.rim);
        let point = ring_point(centre, radii, corners);
        let mut quads = Vec::with_capacity(corners * 2);
        for step in 0..corners {
            let next = (step + 1) % corners;
            quads.push(GlowQuad {
                corners: [centre, point(1.0, step), point(1.0, next), centre],
                alphas: [1.0; 4],
            });
            quads.push(GlowQuad {
                corners: [
                    point(1.0, step),
                    point(self.rim, step),
                    point(self.rim, next),
                    point(1.0, next),
                ],
                alphas: [1.0, 0.0, 0.0, 1.0],
            });
        }
        quads
    }

    /// A soft spot around `centre`, `radii` wide and tall: `alpha` in the middle and clear at the edge.
    pub fn spot(&self, centre: (f64, f64), radii: (f64, f64), alpha: f32) -> Vec<GlowQuad> {
        let corners = self.spot_corners;
        let point = ring_point(centre, radii, corners);
        let [(inner, inner_share), (outer, outer_share)] = self.spot_rings;
        let (near, far) = (alpha * inner_share, alpha * outer_share);
        let mut quads = Vec::with_capacity(corners * 2);
        for step in 0..corners {
            let next = (step + 1) % corners;
            quads.push(GlowQuad {
                corners: [centre, point(inner, step), point(inner, next), centre],
                alphas: [alpha, near, near, alpha],
            });
            quads.push(GlowQuad {
                corners: [
                    point(inner, step),
                    point(outer, step),
                    point(outer, next),
                    point(inner, next),
                ],
                alphas: [near, far, far, near],
            });
        }
        quads
    }

    /// A glint around `centre`: four thin arms `reach` pixels long, turned by `turn` radians.
    pub fn star(&self, centre: (f64, f64), reach: f64, turn: f64) -> Vec<GlowQuad> {
        let waist = reach * self.star_waist.0;
        let share = self.star_waist.1;
        (0..4)
            .map(|arm| {
                let at = along(centre, turn + f64::from(arm) * FRAC_PI_2);
                GlowQuad {
                    corners: [centre, at(waist, waist), at(reach, 0.0), at(waist, -waist)],
                    alphas: [1.0, share, 0.0, share],
                }
            })
            .collect()
    }

    /// The halves of a pointed flake `length` pixels long, along `turn` and tumbled by `flip`, in radians.
    pub fn flake(
        &self,
        centre: (f64, f64),
        length: f64,
        turn: f64,
        flip: f64,
    ) -> [Vec<GlowQuad>; 2] {
        let (width, least) = self.flake_width;
        let wide = length * width * flip.cos().abs().max(least);
        let at = along(centre, turn);
        let half = |side: f64| {
            let rim: Vec<(f64, f64)> = (0..=FLAKE_STEPS)
                .map(|step| {
                    let t = step as f64 / FLAKE_STEPS as f64;
                    let swell = (PI * t).sin().powf(0.8) * (0.8 + 0.2 * t);
                    at(length / 2.0 * (1.0 - 2.0 * t), side * wide * swell)
                })
                .collect();
            rim.windows(3)
                .step_by(2)
                .map(|points| GlowQuad {
                    corners: [centre, points[0], points[1], points[2]],
                    alphas: [1.0; 4],
                })
                .collect()
        };
        [half(1.0), half(-1.0)]
    }
}

impl Default for GlowShapes {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The corners of the rings around `centre`, by the share of `radii` and the step out of `corners`.
fn ring_point(
    centre: (f64, f64),
    radii: (f64, f64),
    corners: usize,
) -> impl Fn(f64, usize) -> (f64, f64) {
    move |ring, step| {
        let angle = step as f64 / corners as f64 * TAU;
        (
            centre.0 + radii.0 * ring * angle.cos(),
            centre.1 + radii.1 * ring * angle.sin(),
        )
    }
}

/// The points so far along and to the side of a line from `centre` at `angle`.
fn along(centre: (f64, f64), angle: f64) -> impl Fn(f64, f64) -> (f64, f64) {
    let (sin, cos) = angle.sin_cos();
    move |out, side| {
        (
            centre.0 + cos * out - sin * side,
            centre.1 + sin * out + cos * side,
        )
    }
}

#[cfg(test)]
#[path = "shapes.test.rs"]
mod tests;
