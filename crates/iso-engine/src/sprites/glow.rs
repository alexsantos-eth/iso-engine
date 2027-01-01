use iso_engine_core::scene_order::compare_draw_keys;

use super::{DrawKind, SpriteAtlas, SpriteDraw};

/// One quad of a glow: its corners on screen and how opaque the light is at each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlowQuad {
    /// Where its corners are on the screen.
    pub corners: [(f64, f64); 4],
    /// How strong the light is at each corner, from 0 to 1.
    pub alphas: [f32; 4],
}

/// One corner of a glow: where it falls on screen and how opaque the light is there.
pub(super) type GlowCorner = ((f64, f64), f32);

/// How many of the last corners a new one is matched against when a glow is welded.
const WELD_REACH: usize = 6;

/// Whether any of `quads` reaches into a screen of `size` pixels.
pub(super) fn glow_reaches(quads: &[GlowQuad], size: (f64, f64)) -> bool {
    let (mut low, mut high) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for &(x, y) in quads.iter().flat_map(|quad| &quad.corners) {
        low = (low.0.min(x), low.1.min(y));
        high = (high.0.max(x), high.1.max(y));
    }
    high.0 >= 0.0 && high.1 >= 0.0 && low.0 <= size.0 && low.1 <= size.1
}

/// The index of `corner` in `corners`, reusing the first one or a recent one that is the same.
fn weld_corner(corners: &mut Vec<GlowCorner>, corner: GlowCorner) -> u16 {
    if corners.first() == Some(&corner) {
        return 0;
    }
    let recent = corners.len().saturating_sub(WELD_REACH);
    let found = corners[recent..].iter().rposition(|known| *known == corner);
    let index = found.map_or(corners.len(), |at| recent + at);
    if found.is_none() {
        corners.push(corner);
    }
    index as u16
}

/// Fills `corners` and `indices` with the triangles of `quads`: shared corners once, no empty triangles.
pub(super) fn weld_glow(quads: &[GlowQuad], corners: &mut Vec<GlowCorner>, indices: &mut Vec<u16>) {
    corners.clear();
    indices.clear();
    for quad in quads {
        let mut at = [0u16; 4];
        for (slot, corner) in at.iter_mut().zip(quad.corners.iter().zip(&quad.alphas)) {
            *slot = weld_corner(corners, (*corner.0, *corner.1));
        }
        for [a, b, c] in [[at[0], at[1], at[2]], [at[0], at[2], at[3]]] {
            if a != b && b != c && a != c {
                indices.extend_from_slice(&[a, b, c]);
            }
        }
    }
}

/// Whether the sprite drawn by `draw` is solid at the screen point `at`: inside its band, if it is cut to one.
fn solid_at(atlas: &SpriteAtlas, draw: &SpriteDraw, at: (f64, f64)) -> bool {
    let (frame, layout, band) = match &draw.kind {
        DrawKind::Sprite {
            frame,
            layout,
            band,
            ..
        }
        | DrawKind::Shaded {
            frame,
            layout,
            band,
            ..
        } => (*frame, layout, band.as_ref()),
        _ => return false,
    };
    let (along, down) = (
        (at.0 - layout.x) / layout.width,
        (at.1 - layout.y) / layout.height,
    );
    if let Some(band) = band
        && !inside_convex(band.corners(), at)
    {
        return false;
    }
    atlas
        .cover_of_frame(frame)
        .is_some_and(|mask| mask.solid_at(along, down))
}

/// Whether `at` lies inside the convex polygon `corners`, whichever way it winds.
fn inside_convex(corners: &[(f64, f64)], at: (f64, f64)) -> bool {
    let (mut positive, mut negative) = (false, false);
    for (index, &(x, y)) in corners.iter().enumerate() {
        let (next_x, next_y) = corners[(index + 1) % corners.len()];
        let cross = (next_x - x) * (at.1 - y) - (next_y - y) * (at.0 - x);
        positive |= cross > 0.0;
        negative |= cross < 0.0;
    }
    !(positive && negative)
}

/// Takes the light out of the corners of every glow marked `hidden_by_scene` that something in front covers.
pub fn hide_behind_scene(atlas: &SpriteAtlas, scene: &[SpriteDraw], glows: &mut [SpriteDraw]) {
    let layer = atlas.config.standing_layer;
    hide_where(scene, glows, layer, |draw, at| solid_at(atlas, draw, at));
}

/// [`hide_behind_scene`] for what stands on `layer`, with `solid` saying where a sprite is solid.
fn hide_where(
    scene: &[SpriteDraw],
    glows: &mut [SpriteDraw],
    layer: i32,
    solid: impl Fn(&SpriteDraw, (f64, f64)) -> bool,
) {
    for glow in glows.iter_mut() {
        let key = glow.key;
        let DrawKind::Glow {
            quads,
            hidden_by_scene: Some(own),
            ..
        } = &mut glow.kind
        else {
            continue;
        };
        let own = *own;
        let (mut low, mut high) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
        for corner in quads.iter().flat_map(|quad| quad.corners) {
            low = (low.0.min(corner.0), low.1.min(corner.1));
            high = (high.0.max(corner.0), high.1.max(corner.1));
        }
        let covers: Vec<&SpriteDraw> = scene
            .iter()
            .filter(|draw| draw.key.layer == layer)
            .filter(|draw| compare_draw_keys(&draw.key, &key) == std::cmp::Ordering::Greater)
            .filter(|draw| match &draw.kind {
                DrawKind::Sprite { frame, .. } | DrawKind::Shaded { frame, .. }
                    if Some(*frame) == own =>
                {
                    false
                }
                DrawKind::Sprite { layout, .. } | DrawKind::Shaded { layout, .. } => {
                    layout.x < high.0
                        && layout.x + layout.width > low.0
                        && layout.y < high.1
                        && layout.y + layout.height > low.1
                }
                _ => false,
            })
            .collect();
        if covers.is_empty() {
            continue;
        }
        for quad in quads.iter_mut() {
            for (corner, alpha) in quad.corners.iter().zip(quad.alphas.iter_mut()) {
                if covers.iter().any(|draw| solid(draw, *corner)) {
                    *alpha = 0.0;
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "glow.test.rs"]
mod tests;
