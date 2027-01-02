use iso_engine_core::scene_order::DrawKey;
use macroquad::prelude::Color;

use crate::sprites::{GlowQuad, SpriteDraw};

/// The tone `0xRRGGBB` at `alpha`.
pub fn tone(rgb: u32, alpha: f32) -> Color {
    with_alpha(Color::from_hex(rgb), alpha)
}

/// The same colour at another alpha.
pub fn with_alpha(colour: Color, alpha: f32) -> Color {
    Color { a: alpha, ..colour }
}

/// Queues `quads` as light that what stands in front of it hides.
pub fn push_glow(key: DrawKey, quads: Vec<GlowQuad>, colour: Color, out: &mut Vec<SpriteDraw>) {
    out.push(SpriteDraw::glow(key, quads, colour).hidden_by_scene(None));
}

/// Moves the light queued in `lights` since `from` into the scene while `night` is 0, when nothing darkens it.
pub fn light_by_day(
    (scene, lights): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
    from: usize,
    night: f32,
) {
    if night <= 0.0 && from < lights.len() {
        scene.extend(lights.drain(from..));
    }
}

#[cfg(test)]
#[path = "queue.test.rs"]
mod tests;
