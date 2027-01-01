/// The three faces of a voxel seen from the camera, as four screen points each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoxelFaces {
    /// The top, from the far corner, clockwise.
    pub top: [(f64, f64); 4],
    /// The side towards the lower left, from its top left corner, clockwise.
    pub left: [(f64, f64); 4],
    /// The side towards the lower right, from its top left corner, clockwise.
    pub right: [(f64, f64); 4],
}

/// A small voxel standing on the ground, `size` tiles wide, its bottom centred on the origin.
pub fn voxel_faces(size: f64, tile_width: f64, tile_height: f64, box_height: f64) -> VoxelFaces {
    let w = size * tile_width / 2.0;
    let t = size * tile_height / 2.0;
    let v = size * box_height;
    VoxelFaces {
        top: [(0.0, -v - t), (w, -v), (0.0, -v + t), (-w, -v)],
        left: [(-w, -v), (0.0, -v + t), (0.0, t), (-w, 0.0)],
        right: [(0.0, -v + t), (w, -v), (w, 0.0), (0.0, t)],
    }
}

#[cfg(test)]
#[path = "voxel.test.rs"]
mod tests;
