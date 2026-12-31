/// The farthest a point is told to be from the shore, in cells: past it the water is plain deep.
pub const SHORE_REACH: f32 = 6.0;

/// How the distance to the shore is measured.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShoreConfig {
    /// The farthest a point is told to be from the shore, in cells.
    pub reach: f32,
    /// What one step across a cell edge costs in the distance.
    pub edge_cost: f32,
    /// What one step across a cell corner costs in the distance.
    pub corner_cost: f32,
}

impl ShoreConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        reach: SHORE_REACH,
        edge_cost: 1.0,
        corner_cost: 1.414,
    };
}

impl Default for ShoreConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl ShoreConfig {
    /// What a cell past the reach reads.
    fn far(&self) -> f32 {
        self.reach + 0.5
    }
}

/// The distance to the shore of every cell of a rectangle of the world, from the middle of the cell.
#[derive(Clone, Debug, PartialEq)]
pub struct ShoreField {
    config: ShoreConfig,
    min: (i32, i32),
    size: (usize, usize),
    cells: Vec<f32>,
}

impl ShoreField {
    /// The field over `min..=max` (corners included).
    pub fn new(min: (i32, i32), max: (i32, i32), open: impl Fn(i32, i32) -> bool) -> Self {
        Self::with_config(ShoreConfig::DEFAULT, min, max, open)
    }

    /// [`new`](Self::new) measured as `config` says.
    pub fn with_config(
        config: ShoreConfig,
        min: (i32, i32),
        max: (i32, i32),
        open: impl Fn(i32, i32) -> bool,
    ) -> Self {
        let width = (i64::from(max.0) - i64::from(min.0) + 1).max(0) as usize;
        let height = (i64::from(max.1) - i64::from(min.1) + 1).max(0) as usize;
        let mut cells = vec![config.far(); width * height];
        for x in 0..width {
            for y in 0..height {
                if !open(min.0 + x as i32, min.1 + y as i32) {
                    cells[x * height + y] = 0.0;
                }
            }
        }
        let mut field = Self {
            config,
            min,
            size: (width, height),
            cells,
        };
        field.sweep(false);
        field.sweep(true);
        field
    }

    /// One pass of the chamfer distance, forwards or backwards over the rectangle.
    fn sweep(&mut self, backwards: bool) {
        let (width, height) = self.size;
        let (edge, corner) = (self.config.edge_cost, self.config.corner_cost);
        let ahead: [(i64, i64, f32); 4] = if backwards {
            [(1, 0, edge), (0, 1, edge), (1, 1, corner), (-1, 1, corner)]
        } else {
            [
                (-1, 0, edge),
                (0, -1, edge),
                (-1, -1, corner),
                (1, -1, corner),
            ]
        };
        for step in 0..width * height {
            let at = if backwards {
                width * height - 1 - step
            } else {
                step
            };
            let (x, y) = ((at / height) as i64, (at % height) as i64);
            let mut best = self.cells[at];
            for (dx, dy, cost) in ahead {
                let (nx, ny) = (x + dx, y + dy);
                if nx < 0 || ny < 0 || nx >= width as i64 || ny >= height as i64 {
                    continue;
                }
                best = best.min(self.cells[nx as usize * height + ny as usize] + cost);
            }
            self.cells[at] = best;
        }
    }

    /// The distance of cell `(x, y)` to the shore, in cells; a cell past [`SHORE_REACH`] reads half a cell more.
    pub fn cell(&self, x: i32, y: i32) -> f32 {
        let (dx, dy) = (
            i64::from(x) - i64::from(self.min.0),
            i64::from(y) - i64::from(self.min.1),
        );
        if dx < 0 || dy < 0 || dx >= self.size.0 as i64 || dy >= self.size.1 as i64 {
            return self.config.far();
        }
        self.cells[dx as usize * self.size.1 + dy as usize]
    }

    /// The distance to the shore at the lattice corner `(x, y)`, the point shared by the cells `(x - 1, y - 1)`.
    pub fn corner(&self, x: i32, y: i32) -> f32 {
        let sum =
            self.cell(x - 1, y - 1) + self.cell(x, y - 1) + self.cell(x - 1, y) + self.cell(x, y);
        (sum / 4.0 - 0.5).clamp(0.0, self.config.reach)
    }

    /// The four corners of cell `(x, y)`, from the one towards the camera, clockwise.
    pub fn corners(&self, x: i32, y: i32) -> [f32; 4] {
        [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(dx, dy)| self.corner(x + dx, y + dy))
    }
}

#[cfg(test)]
#[path = "shore.test.rs"]
mod tests;
