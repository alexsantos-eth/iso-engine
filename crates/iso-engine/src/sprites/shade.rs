use iso_engine_core::lighting::ShadeGrid;

/// How dark each corner of a lattice over a sprite is: the shadows falling on it.
#[derive(Clone, Debug)]
pub struct ShadeLattice {
    pub(super) columns: u32,
    pub(super) rows: u32,
    /// One factor to multiply the artwork by per corner, row by row from its top left.
    light: Vec<f32>,
}

impl ShadeLattice {
    /// The lattice that draws `grid` faded by `fade`: a corner shaded `v` keeps `1 − v · fade` of its colour.
    pub fn faded(grid: &ShadeGrid, fade: f32) -> Self {
        let fade = fade.clamp(0.0, 1.0);
        let (columns, rows) = (grid.columns(), grid.rows());
        let mut light = Vec::with_capacity(((columns + 1) * (rows + 1)) as usize);
        for row in 0..=rows {
            for column in 0..=columns {
                light.push((1.0 - grid.at(column, row) * fade).clamp(0.0, 1.0));
            }
        }
        Self {
            columns,
            rows,
            light,
        }
    }

    /// A lattice straight from coverage values, row by row, for a surface that has no artwork of its own.
    pub fn from_coverage(columns: u32, rows: u32, coverage: Vec<f32>) -> Self {
        let light = coverage
            .into_iter()
            .map(|value| (1.0 - value).clamp(0.0, 1.0))
            .collect();
        Self {
            columns,
            rows,
            light,
        }
    }

    /// The light `along` across the lattice and `down` it, both in `[0, 1]`, read between the corners around.
    pub fn light_in(&self, along: f32, down: f32) -> f32 {
        let place = |value: f32, count: u32| {
            let scaled = (value.clamp(0.0, 1.0)) * count as f32;
            let first = (scaled.floor() as u32).min(count.saturating_sub(1));
            (first, scaled - first as f32)
        };
        let (column, tx) = place(along, self.columns);
        let (row, ty) = place(down, self.rows);
        let top = self.light_at(column, row)
            + (self.light_at(column + 1, row) - self.light_at(column, row)) * tx;
        let bottom = self.light_at(column, row + 1)
            + (self.light_at(column + 1, row + 1) - self.light_at(column, row + 1)) * tx;
        top + (bottom - top) * ty
    }

    /// The light at a corner of the lattice.
    pub(super) fn light_at(&self, column: u32, row: u32) -> f32 {
        self.light[(row * (self.columns + 1) + column) as usize]
    }
}

/// A corner of a band: where it lands on screen and where it reads the artwork.
pub(super) type Corner = ((f64, f64), (f64, f64));

/// Cuts a convex `polygon` by the lines of a lattice over the artwork, so that each piece lies in one cell.
pub(super) fn lattice_pieces(polygon: &[Corner], columns: u32, rows: u32) -> Vec<Vec<Corner>> {
    let (mut lo, mut hi) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for &(_, (u, v)) in polygon {
        lo = (lo.0.min(u), lo.1.min(v));
        hi = (hi.0.max(u), hi.1.max(v));
    }
    let span = |low: f64, high: f64, count: u32| {
        let last = count.saturating_sub(1);
        let first = ((low.clamp(0.0, 1.0) * f64::from(count)).floor() as u32).min(last);
        let end = ((high.clamp(0.0, 1.0) * f64::from(count)).floor() as u32).min(last);
        first..=end
    };
    let mut pieces = Vec::new();
    for row in span(lo.1, hi.1, rows) {
        for column in span(lo.0, hi.0, columns) {
            let (u0, u1) = (
                f64::from(column) / f64::from(columns),
                f64::from(column + 1) / f64::from(columns),
            );
            let (v0, v1) = (
                f64::from(row) / f64::from(rows),
                f64::from(row + 1) / f64::from(rows),
            );
            let mut piece = polygon.to_vec();
            piece = clip_corners(piece, |uv| uv.0 - u0);
            piece = clip_corners(piece, |uv| u1 - uv.0);
            piece = clip_corners(piece, |uv| uv.1 - v0);
            piece = clip_corners(piece, |uv| v1 - uv.1);
            if piece.len() >= 3 {
                pieces.push(piece);
            }
        }
    }
    pieces
}

/// The part of a convex polygon where `inside` of the reading position is not negative.
fn clip_corners(polygon: Vec<Corner>, inside: impl Fn((f64, f64)) -> f64) -> Vec<Corner> {
    let mut out = Vec::with_capacity(polygon.len() + 2);
    for (i, &to) in polygon.iter().enumerate() {
        let from = polygon[(i + polygon.len() - 1) % polygon.len()];
        let (d_from, d_to) = (inside(from.1), inside(to.1));
        if (d_from < 0.0) != (d_to < 0.0) {
            let t = d_from / (d_from - d_to);
            out.push((
                (
                    from.0.0 + (to.0.0 - from.0.0) * t,
                    from.0.1 + (to.0.1 - from.0.1) * t,
                ),
                (
                    from.1.0 + (to.1.0 - from.1.0) * t,
                    from.1.1 + (to.1.1 - from.1.1) * t,
                ),
            ));
        }
        if d_to >= 0.0 {
            out.push(to);
        }
    }
    out
}

#[cfg(test)]
#[path = "shade.test.rs"]
mod tests;
