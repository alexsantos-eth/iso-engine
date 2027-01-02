use super::{MapCell, MapGrid};

/// How much a minimap shows, how often it is made again and how it tells high ground from low.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MinimapConfig {
    /// Columns from its middle to its edge.
    pub radius: i32,
    /// Longest it goes without being made again while its middle does not move, in milliseconds.
    pub refresh_ms: f64,
    /// How much lighter each block of height is.
    pub shade_step: f32,
    /// The darkest and the lightest that height makes a colour.
    pub shade_range: (f32, f32),
    /// Colour of what was never discovered.
    pub unseen: [u8; 3],
}

impl MinimapConfig {
    /// Twenty columns around the player, made again every 0.6 seconds.
    pub const DEFAULT: Self = Self {
        radius: 20,
        refresh_ms: 600.0,
        shade_step: 0.05,
        shade_range: (0.7, 1.3),
        unseen: [38, 42, 56],
    };

    /// `colour` as it is `elevation` blocks high.
    pub fn shade(&self, colour: [u8; 3], elevation: i32) -> [u8; 3] {
        let (darkest, lightest) = self.shade_range;
        let factor = (1.0 + self.shade_step * elevation as f32).clamp(darkest, lightest);
        colour.map(|channel| (f32::from(channel) * factor).round().min(255.0) as u8)
    }

    /// The picture of `grid`, in RGBA and row by row. `look` gives the colour and the height of each column.
    pub fn paint<T>(&self, grid: &MapGrid<T>, look: impl Fn(&T) -> ([u8; 3], i32)) -> Vec<u8> {
        let painted = grid.cells().iter().flat_map(|cell| {
            let ([r, g, b], alpha) = match cell {
                MapCell::Outside => ([0; 3], 0),
                MapCell::Unseen => (self.unseen, 255),
                MapCell::Land(land) => {
                    let (colour, elevation) = look(land);
                    (self.shade(colour, elevation), 255)
                }
            };
            [r, g, b, alpha]
        });
        painted.collect()
    }
}

impl Default for MinimapConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;
