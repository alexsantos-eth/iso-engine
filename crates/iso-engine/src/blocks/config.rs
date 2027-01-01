/// How the blocks of the ground are drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlockConfig {
    /// The layer of a cell the blocks are drawn in, under everything else.
    pub layer: i32,
    /// The layer of the foam: over the shadows and the reflections on the water.
    pub foam_layer: i32,
    /// Blocks under the top of a column that are drawn at most, where the ground in front drops.
    pub deepest: i32,
    /// How near the shore a corner of a cell of water lies, in cells, for the cell to have foam.
    pub foam_reach: f32,
    /// How high foam climbs the side of a bank, in blocks.
    pub wall_foam_height: f64,
    /// The share of a blended block its fringe covers, by how many of its corners touch it.
    pub fringe_cover: [f32; 5],
}

impl BlockConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        layer: 0,
        foam_layer: 2,
        deepest: 10,
        foam_reach: 1.0,
        wall_foam_height: 0.55,
        fringe_cover: [0.0, 0.3, 0.6, 0.85, 1.0],
    };
}

impl Default for BlockConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;
