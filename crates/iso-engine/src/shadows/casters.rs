use std::rc::Rc;

use iso_engine_core::assets::{InkBox, SpriteLayout, ink_layout};
use iso_engine_core::footprint::{strip_cell, strip_count};
use iso_engine_core::lighting::{
    BoxMetrics, GroundCast, ShadeGrid, ShadowCaster, ShadowReceiver, ShadowVolumes, SpriteExtent,
};
use iso_engine_core::projection::ScreenPoint;

use super::{SilhouetteMasks, StandingSprite};
use crate::sprites::ShadeLattice;

/// The shapes that cast: the outline of every sprite, and the volume of those that have one.
pub(super) struct Shapes {
    pub(super) masks: SilhouetteMasks,
    pub(super) volumes: ShadowVolumes,
    pub(super) metrics: BoxMetrics,
}

impl Shapes {
    /// What `sprite` casts: one piece per column of the screen its footprint covers.
    pub(super) fn casters_of(&self, sprite: &StandingSprite<'_>) -> Vec<ShadowCaster> {
        let (Some(silhouette), Some(extent)) =
            (self.masks.index_of(sprite.source), self.extent_of(sprite))
        else {
            return Vec::new();
        };
        let size = sprite.footprint.size();
        let strips = strip_count(size);
        let from_left = sprite.footprint.strips_from_left();
        let (half, quarter) = (self.metrics.tile_width / 2.0, self.metrics.tile_width / 4.0);
        let step_x = if from_left { half } else { -half };
        let volume = self.volumes.index_of(sprite.source);
        let anchor_keys_first = strip_cell(size, from_left, 0) == (0, 0);
        let caster = |(dx, dy): (i32, i32), crop, cast| ShadowCaster {
            foot: (
                f64::from(sprite.cell.x + dx) + 0.5,
                f64::from(sprite.cell.y + dy) + 0.5,
            ),
            elevation: sprite.elevation,
            extent: SpriteExtent {
                left: extent.left - f64::from(dx - dy) * half,
                top: extent.top + f64::from(dx + dy) * quarter,
                ..extent
            },
            silhouette,
            crop,
            cast,
        };
        let mut casters: Vec<ShadowCaster> = (0..strips)
            .map(|index| {
                let cast = match (volume, index) {
                    (None, _) => GroundCast::Silhouette,
                    (Some(volume), 0) if anchor_keys_first => GroundCast::Volume(volume),
                    (Some(_), _) => GroundCast::Skip,
                };
                caster(
                    strip_cell(size, from_left, index),
                    strip_crop(index, strips, step_x),
                    cast,
                )
            })
            .collect();
        if let (Some(volume), false) = (volume, anchor_keys_first) {
            casters.push(caster((0, 0), Some((0.0, 0.0)), GroundCast::Volume(volume)));
        }
        casters
    }

    /// What `sprite` is to the shadows that fall on it.
    pub(super) fn receiver_of(&self, sprite: &StandingSprite<'_>) -> Option<ShadowReceiver> {
        Some(ShadowReceiver {
            foot: (
                f64::from(sprite.cell.x) + 0.5,
                f64::from(sprite.cell.y) + 0.5,
            ),
            elevation: sprite.elevation,
            extent: self.extent_of(sprite)?,
        })
    }

    fn extent_of(&self, sprite: &StandingSprite<'_>) -> Option<SpriteExtent> {
        let ink = self.masks.ink_of(sprite.source)?;
        Some(extent_of_ink(ink, self.metrics.tile_width))
    }
}

/// What a strip of a drawing keeps of its width, from the foot of the strip, or `None` for all of it.
fn strip_crop(index: i32, strips: i32, step_x: f64) -> Option<(f64, f64)> {
    if strips <= 1 || step_x == 0.0 {
        return None;
    }
    Some((
        if index == 0 {
            f64::NEG_INFINITY
        } else {
            step_x.min(0.0)
        },
        if index == strips - 1 {
            f64::INFINITY
        } else {
            step_x.max(0.0)
        },
    ))
}

/// The rectangle a sprite takes around the point it stands on, where a tile is `tile_width` pixels wide.
pub fn extent_of_ink(ink: InkBox, tile_width: f64) -> SpriteExtent {
    let layout = ink_layout(ScreenPoint { x: 0.0, y: 0.0 }, ink, tile_width);
    SpriteExtent {
        left: layout.x,
        top: layout.y,
        width: layout.width,
        height: layout.height,
    }
}

/// What a sprite drawn in `layout`, with its `feet` on the screen and its `foot` in the world, receives shadows as.
pub fn receiver_of(
    layout: SpriteLayout,
    feet: ScreenPoint,
    foot: (f64, f64),
    elevation: f64,
) -> ShadowReceiver {
    ShadowReceiver {
        foot,
        elevation,
        extent: SpriteExtent {
            left: layout.x - feet.x,
            top: layout.y - feet.y,
            width: layout.width,
            height: layout.height,
        },
    }
}

/// The shadows of `grid` at `fade` of their strength, ready to draw a sprite with, or `None` if none would show.
pub fn lattice_of(grid: &ShadeGrid, fade: f32) -> Option<Rc<ShadeLattice>> {
    (fade > 0.0 && !grid.is_clear()).then(|| Rc::new(ShadeLattice::faded(grid, fade)))
}

#[cfg(test)]
#[path = "casters.test.rs"]
mod tests;
