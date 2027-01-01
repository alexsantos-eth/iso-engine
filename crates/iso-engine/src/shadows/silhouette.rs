use iso_engine_core::assets::SpriteFrame;
use iso_engine_core::lighting::{
    PhaseLight, ShadowPoint, SilhouetteCaster, SilhouetteConfig, SilhouettePiece,
    silhouette_pieces_with,
};
use iso_engine_core::projection::ProjectionConfig;
use iso_engine_core::scene_order::ground_key;

use super::world::level_at;
use super::{BakedShadows, ShadowWorld};
use crate::sprites::SpriteDraw;

/// How the shadow of a moving body looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SilhouetteStyle {
    /// How it is laid on uneven ground.
    pub pieces: SilhouetteConfig,
    /// How dark it is next to a baked shadow of the same light.
    pub strength: f64,
    /// The share of its darkness it loses when the body is high up.
    pub air_fade: f64,
    /// Blocks over the ground at which a body counts as high up.
    pub high: f64,
    /// How far its edge is softened, in widths of a tile; 0 leaves it sharp.
    pub soften: f64,
    /// How dark each of the five copies that soften the edge is: the shadow divided by this.
    pub soften_share: f32,
    /// The layer of a cell it is drawn in.
    pub layer: i32,
}

impl SilhouetteStyle {
    /// A shadow a little darker than the baked ones, so that it reads inside them.
    pub const DEFAULT: Self = Self {
        pieces: SilhouetteConfig::DEFAULT,
        strength: 1.1,
        air_fade: 0.5,
        high: 3.0,
        soften: 0.012,
        soften_share: 4.0,
        layer: 1,
    };

    /// How dark each corner of the shadow is, where the ground already is as dark as `there`.
    fn alpha_over(&self, own: f32, there: f32) -> f32 {
        ((own - there) / (1.0 - there).max(1e-3)).max(0.0)
    }

    /// Where the copies of the shadow go and how dark each is.
    fn copies(&self, tile_width: f64) -> (Vec<(f64, f64)>, f32) {
        let away = tile_width * self.soften;
        if away <= 0.0 {
            return (vec![(0.0, 0.0)], 1.0);
        }
        let around = [
            (0.0, 0.0),
            (away, 0.0),
            (-away, 0.0),
            (0.0, away),
            (0.0, -away),
        ];
        (around.to_vec(), 1.0 / self.soften_share)
    }
}

impl Default for SilhouetteStyle {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The artwork whose outline is the shadow: a texture of the atlas and a frame in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SilhouetteArt {
    /// The texture, as [`SpriteDraw::whole`] takes it.
    pub texture: usize,
    /// The frame.
    pub frame: SpriteFrame,
}

/// Queues the shadow of a moving body: its drawing laid on the ground, and only what the `baked` ones lack there.
pub fn push_silhouette_shadow<W: ShadowWorld>(
    style: &SilhouetteStyle,
    (world, light, baked): (&W, PhaseLight, Option<&BakedShadows>),
    (art, caster): (SilhouetteArt, &SilhouetteCaster),
    projection: ProjectionConfig,
    out: &mut Vec<SpriteDraw>,
) {
    let level = |x, y| level_at(world, x, y).map(|level| level as i32);
    let pieces = silhouette_pieces_with(style.pieces, caster, &light.shadow, projection, level);
    let Some(first) = pieces.first() else {
        return;
    };
    let points: Vec<ShadowPoint> = pieces.iter().flat_map(points_of).collect();
    let there = baked.map_or_else(Vec::new, |baked| baked.darkness_at(world, &points));
    let mut there = there.into_iter().chain(std::iter::repeat(0.0));
    let air = ((caster.elevation - f64::from(first.level)) / style.high).clamp(0.0, 1.0);
    let own = (light.opacity() * (1.0 - air * style.air_fade) * style.strength) as f32;
    let (copies, share) = style.copies(projection.tile_width);
    for piece in pieces {
        let alphas: Vec<f32> = there
            .by_ref()
            .take(piece.world.len())
            .map(|there| style.alpha_over(own, there) * share)
            .collect();
        let key = ground_key(
            f64::from(piece.cell.x) + 0.5,
            f64::from(piece.cell.y) + 0.5,
            f64::from(piece.level),
            style.layer,
            projection.tile_height,
        );
        for (dx, dy) in &copies {
            let points = piece.points.iter().map(|p| (p.0 + dx, p.1 + dy)).collect();
            let corners = (points, piece.uv.clone(), alphas.clone());
            out.push(SpriteDraw::silhouette(key, art.texture, art.frame, corners));
        }
    }
}

/// The corners of a piece, in the world.
fn points_of(piece: &SilhouettePiece) -> impl Iterator<Item = ShadowPoint> + '_ {
    let elevation = f64::from(piece.level);
    let at = move |&(x, y): &(f64, f64)| ShadowPoint { x, y, elevation };
    piece.world.iter().map(at)
}

#[cfg(test)]
#[path = "silhouette.test.rs"]
mod tests;
