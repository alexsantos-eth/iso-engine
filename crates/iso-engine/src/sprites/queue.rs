use iso_engine_core::lighting::cast_pieces;
use iso_engine_core::scene_order::compare_draw_keys;
use macroquad::prelude::*;

use super::marks::Veil;
use super::{ATLAS_TEXTURE, DrawKind, SpriteAtlas, SpriteDraw};
use crate::presentation::{DepthFrame, Focus};

/// Sorts the queued sprites far to near and draws them, with `material` bound throughout.
pub fn draw_sorted(atlas: &mut SpriteAtlas, material: Option<&Material>, draws: &mut [SpriteDraw]) {
    if let Some(material) = material {
        gl_use_material(material);
    }
    draw_queue(atlas, draws, material.is_some());
    if material.is_some() {
        gl_use_default_material();
    }
}

/// Redraws the sorted `draws` as depths for the depth of field, with the depth material bound by the caller.
pub fn draw_depth(atlas: &mut SpriteAtlas, draws: &[SpriteDraw], frame: &DepthFrame) {
    let plain = Veil::of(1.0, false);
    for draw in draws {
        atlas.stamp = Some(frame.stamp(draw.key, draw.focus));
        match &draw.kind {
            DrawKind::Shaded {
                texture,
                frame,
                band: None,
                layout,
                shade,
                ..
            } if draw.focus == Focus::Subject => {
                atlas.draw_shaded(*texture, *frame, *layout, (shade.as_ref(), WHITE), plain);
            }
            DrawKind::Sprite {
                texture,
                frame,
                band,
                layout,
                opacity,
                ..
            }
            | DrawKind::Shaded {
                texture,
                frame,
                band,
                layout,
                opacity,
                ..
            } if *opacity >= 1.0 => match band {
                Some(band) => atlas.draw_band(*texture, *frame, band, None, WHITE, plain),
                None => atlas.draw_veiled(*texture, *frame, *layout, WHITE, plain),
            },
            DrawKind::Leaning {
                texture,
                frame,
                corners,
                ..
            } => atlas.draw_quad(*texture, *frame, corners, None),
            DrawKind::Water {
                corners,
                world,
                shore,
            } => atlas.draw_water(corners, world, shore),
            DrawKind::Voxel {
                faces,
                colours,
                lit,
                cloud: None,
            } => atlas.draw_voxel(faces, colours, *lit, None),
            _ => {}
        }
    }
    atlas.stamp = None;
}

/// Sorts and draws `draws`; `dithered` says whether the scene material is bound.
fn draw_queue(atlas: &mut SpriteAtlas, draws: &mut [SpriteDraw], dithered: bool) {
    draws.sort_by(|a, b| compare_draw_keys(&a.key, &b.key));
    for draw in draws.iter() {
        atlas.glow_run(matches!(draw.kind, DrawKind::Glow { .. }));
        match &draw.kind {
            DrawKind::Sprite {
                texture,
                frame,
                band: Some(band),
                tint,
                opacity,
                ..
            } => {
                atlas.draw_band(
                    *texture,
                    *frame,
                    band,
                    None,
                    *tint,
                    Veil::of(*opacity, dithered),
                );
            }
            DrawKind::Sprite {
                texture,
                frame,
                layout,
                band: None,
                tint,
                opacity,
            } => {
                if *opacity < 1.0 || draw.focus == Focus::Subject {
                    atlas.draw_veiled(
                        *texture,
                        *frame,
                        *layout,
                        *tint,
                        Veil::of(*opacity, dithered),
                    );
                } else if dithered
                    && *texture == ATLAS_TEXTURE
                    && matches!(draw.focus, Focus::Surface { .. })
                {
                    atlas.draw_terrain(*frame, *layout, *tint);
                } else {
                    atlas.draw(*texture, *frame, *layout, *tint);
                }
            }
            DrawKind::Shaded {
                texture,
                frame,
                shade,
                band: Some(band),
                opacity,
                ..
            } => {
                atlas.draw_band(
                    *texture,
                    *frame,
                    band,
                    Some(shade.as_ref()),
                    WHITE,
                    Veil::of(*opacity, dithered),
                );
            }
            DrawKind::Shaded {
                texture,
                frame,
                layout,
                shade,
                band: None,
                tint,
                opacity,
            } => {
                atlas.draw_shaded(
                    *texture,
                    *frame,
                    *layout,
                    (shade.as_ref(), *tint),
                    Veil::of(*opacity, dithered),
                );
            }
            DrawKind::Leaning {
                texture,
                frame,
                corners,
                shade,
            } => {
                atlas.draw_quad(*texture, *frame, corners, shade.as_deref());
            }
            DrawKind::GroundShadow {
                corners,
                map_uv,
                opacity,
            } => {
                atlas.draw_ground_shadow(corners, map_uv, *opacity);
            }
            DrawKind::Reflection {
                texture,
                frame,
                points,
                uv,
                colour,
            } => {
                atlas.draw_reflection(*texture, *frame, points, uv, *colour);
            }
            DrawKind::Water {
                corners,
                world,
                shore,
            } => {
                if dithered {
                    atlas.draw_water(corners, world, shore);
                }
            }
            DrawKind::Foam {
                corners,
                world,
                shore,
            } => {
                if dithered {
                    atlas.draw_foam(corners, world, shore);
                }
            }
            DrawKind::WallFoam { corners, along } => {
                if dithered {
                    atlas.draw_wall_foam(corners, along);
                }
            }
            DrawKind::Voxel {
                faces,
                colours,
                lit,
                cloud,
            } => {
                atlas.draw_voxel(faces, colours, *lit, *cloud);
            }
            DrawKind::Glow { quads, colour, .. } => {
                atlas.draw_glow_of(draw, quads, *colour);
            }
            DrawKind::FaceShadow {
                corners,
                shade,
                opacity,
            } => {
                atlas.draw_face_shadow(corners, shade, *opacity);
            }
            DrawKind::Silhouette {
                texture,
                frame,
                points,
                uv,
                alphas,
            } => {
                atlas.draw_silhouette(*texture, *frame, points, uv, alphas);
            }
            DrawKind::GroundEllipse {
                centre,
                width,
                height,
                alpha,
                shear,
                clip,
            } => {
                let segments = atlas.config.ellipse_segments;
                let triangles =
                    cast_pieces(*centre, *width, *height, *shear, *alpha, clip, segments);
                atlas.draw_ground_ellipse(&triangles);
            }
        }
    }
    atlas.glow_run(false);
}

#[cfg(test)]
#[path = "queue.test.rs"]
mod tests;
