use std::cmp::Ordering;

/// Axis followed by a multi-tile footprint from its anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LengthAxis {
    /// Longer along world `x`.
    X,
    /// Longer along world `y`.
    Y,
}

/// Sort lower depths and layers first. Depth must be finite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawKey {
    /// Distance from the camera; what is farther is drawn first.
    pub depth: f64,
    /// Order between things at the same depth; the higher is drawn later.
    pub layer: i32,
}

/// Depth of a projected block or one tile of a footprint.
pub fn get_draw_depth(
    base_screen_y: f64,
    elevation: f64,
    x: f64,
    tile_height: f64,
    tile: i32,
    axis: LengthAxis,
) -> f64 {
    base_screen_y - f64::from(tile) * (tile_height / 2.0)
        + elevation * 0.001
        + (x + if axis == LengthAxis::X {
            f64::from(tile)
        } else {
            0.0
        }) * 0.0001
}

/// The key of something that stands on the cell whose centre is `(x, y)`, counted in cells from a corner.
pub fn scene_key(x: f64, y: f64, elevation: f64, layer: i32, tile_height: f64) -> DrawKey {
    DrawKey {
        depth: get_draw_depth(
            -(tile_height / 2.0) * (x + y),
            elevation,
            x,
            tile_height,
            0,
            LengthAxis::X,
        ),
        layer,
    }
}

/// The key of the surface of that cell, and of what is painted on it: half a tile behind what stands there.
pub fn ground_key(x: f64, y: f64, elevation: f64, layer: i32, tile_height: f64) -> DrawKey {
    let key = scene_key(x, y, elevation, layer, tile_height);
    DrawKey {
        depth: key.depth - tile_height / 2.0,
        ..key
    }
}

/// Ordering for stable sort. Inputs are finite projected depths from the scene.
pub fn compare_draw_keys(a: &DrawKey, b: &DrawKey) -> Ordering {
    settled(a.depth)
        .cmp(&settled(b.depth))
        .then_with(|| a.layer.cmp(&b.layer))
}

/// Depth on a grid far finer than any real step (the smallest is `0.00005`) and far coarser than float noise.
fn settled(depth: f64) -> i64 {
    (depth * 1e7).round() as i64
}

#[cfg(test)]
#[path = "order.test.rs"]
mod tests;
