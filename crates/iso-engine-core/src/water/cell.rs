/// The water on one cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WaterCell {
    /// The level its top is drawn at, in blocks.
    pub level: f64,
    /// The elevation it sorts by, in blocks: that of its column.
    pub elevation: f64,
    /// How far each corner of its top lies from the shore, in cells, from the one nearest the camera, clockwise.
    pub shore: [f32; 4],
}

#[cfg(test)]
#[path = "cell.test.rs"]
mod tests;
