use iso_engine_core::projection::{ProjectionConfig, VoxelFaces, voxel_faces};
use iso_engine_core::scene_order::DrawKey;
use macroquad::prelude::Color;

use super::AirPoint;
use crate::sprites::SpriteDraw;

/// A small lump `size` tiles wide that rests on `at`, with the tones of its top, its left and its right side.
pub fn cube_draw(
    key: DrawKey,
    (at, size): (AirPoint, f64),
    tones: [Color; 3],
    projection: ProjectionConfig,
) -> SpriteDraw {
    let block = projection
        .elevation_step
        .unwrap_or(projection.tile_height / 2.0);
    let (width, height) = (projection.tile_width, projection.tile_height);
    let foot = at.on_screen(projection);
    let faces = moved_faces(voxel_faces(size, width, height, block), foot);
    SpriteDraw::voxel(key, faces, tones)
}

/// The faces of a small block moved on the screen.
pub fn moved_faces(faces: VoxelFaces, (x, y): (f64, f64)) -> VoxelFaces {
    let moved = |face: [(f64, f64); 4]| face.map(|point| (point.0 + x, point.1 + y));
    VoxelFaces {
        top: moved(faces.top),
        left: moved(faces.left),
        right: moved(faces.right),
    }
}

#[cfg(test)]
#[path = "cube.test.rs"]
mod tests;
