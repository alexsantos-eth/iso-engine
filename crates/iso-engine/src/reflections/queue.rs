use iso_engine_core::assets::{SpriteFrame, SpriteLayout};
use iso_engine_core::projection::{ProjectionConfig, ScreenPoint};
use iso_engine_core::scene_order::ground_key;
use iso_engine_core::water::{
    ReflectedSprite, WaterCell, cell_top, lay_on_water, mirror_sprite, piece_depth, smear_sprite,
    waterline,
};
use macroquad::prelude::Color;

use super::ReflectionStyle;
use super::style::block_height;
use crate::sprites::SpriteDraw;

/// What the water is shown of a sprite.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reflected {
    /// The sprite as the scene draws it. The water turns it upside down.
    Standing,
    /// Artwork of its own, already drawn as the water shows it.
    AsDrawn,
}

/// The sprite the water shows: its artwork and where it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ReflectionSprite {
    /// The texture, as [`SpriteDraw::whole`] takes it.
    pub texture: usize,
    /// The frame.
    pub frame: SpriteFrame,
    /// Where it is drawn on the screen.
    pub layout: SpriteLayout,
    /// Where its feet are on the screen, jump included.
    pub feet: ScreenPoint,
    /// The elevation of its feet in blocks, jump included.
    pub elevation: f64,
    /// Blocks it is off the ground, 0 for what stands.
    pub lift: f64,
}

impl ReflectionSprite {
    /// It in water at `level`.
    fn mirrored(&self, reflected: Reflected, level: f64, block: f64) -> ReflectedSprite {
        let surface = waterline(self.feet.y, self.elevation, level, block);
        match reflected {
            Reflected::Standing => {
                let grounded = self.feet.y + self.lift * block;
                mirror_sprite(self.layout, (grounded + surface) / 2.0)
            }
            Reflected::AsDrawn => lay_on_water(self.layout, surface - self.feet.y),
        }
    }
}

/// Queues what the water of `water_at` shows of `sprite`, cut to each cell of water it falls on.
pub fn push_reflection(
    style: &ReflectionStyle,
    water_at: impl Fn(i32, i32) -> Option<WaterCell>,
    (sprite, reflected): (&ReflectionSprite, Reflected),
    projection: ProjectionConfig,
    out: &mut Vec<SpriteDraw>,
) {
    let block = block_height(projection);
    let level = sprite.mirrored(reflected, sprite.elevation, block);
    let Some(((min_x, min_y), (max_x, max_y))) =
        style.smear.cells(&level, sprite.elevation, projection)
    else {
        return;
    };
    let under = (style.reach * block / projection.tile_height).ceil() as i32;
    let rows = min_y.saturating_sub(under)..=max_y.saturating_add(under);
    let across = min_x.saturating_sub(under)..=max_x.saturating_add(under);
    for (x, y) in across.flat_map(|x| rows.clone().map(move |y| (x, y))) {
        let Some(water) = water_at(x, y).filter(|water| water.level <= sprite.elevation) else {
            continue;
        };
        let mirrored = sprite.mirrored(reflected, water.level, block);
        let top = cell_top((x, y), water.level, projection);
        let Some(piece) = style.smear.piece(&mirrored, &top) else {
            continue;
        };
        let (middle_x, middle_y) = (f64::from(x) + 0.5, f64::from(y) + 0.5);
        let tile_height = projection.tile_height;
        let key = ground_key(
            middle_x,
            middle_y,
            water.elevation,
            style.layer,
            tile_height,
        );
        let surface = waterline(sprite.feet.y, sprite.elevation, water.level, block);
        let radius = style.smear.blur_radius(piece_depth(&piece, surface));
        let mut sharp = Some(piece);
        for tap in style.smear.blur_taps(radius) {
            if tap.alpha <= 0.0 {
                continue;
            }
            let copy = if tap.offset == 0.0 {
                sharp.take()
            } else {
                style
                    .smear
                    .piece(&smear_sprite(&mirrored, tap.offset), &top)
            };
            let Some(copy) = copy else {
                continue;
            };
            let tint = Color {
                a: style.tint.a * tap.alpha as f32,
                ..style.tint
            };
            let (points, uv) = (copy.points, copy.uv);
            out.push(SpriteDraw::reflection(
                key,
                sprite.texture,
                sprite.frame,
                points,
                uv,
                tint,
            ));
        }
    }
}

#[cfg(test)]
#[path = "queue.test.rs"]
mod tests;
