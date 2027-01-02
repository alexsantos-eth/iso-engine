use iso_engine_core::assets::{SpriteBand, SpriteLayout, band_rows, footprint_band};
use iso_engine_core::footprint::{Footprint, strip_cells, strip_count, strip_origin};
use iso_engine_core::projection::{ProjectionConfig, ScreenPoint};
use iso_engine_core::scene_order::{
    CoverMask, Occludee, OcclusionConfig, bounding_layout, cover_share, scene_key,
};

/// A part of a drawing and the middle of the cell it stands on.
pub(super) type Piece = ((f64, f64), SpriteBand);

/// The drawing of something that stands on several cells, to be cut in one part per cell.
pub(super) struct Standing<'a> {
    /// Where the drawing goes on the screen.
    pub(super) layout: SpriteLayout,
    /// Where the drawing is solid, if it was measured.
    pub(super) mask: Option<&'a CoverMask>,
    /// The middle of its anchor cell.
    pub(super) cell: (f64, f64),
    /// The level it stands on, in blocks.
    pub(super) elevation: f64,
    /// The middle of its anchor cell on the screen.
    pub(super) anchor: ScreenPoint,
    /// The cells it covers.
    pub(super) footprint: Footprint,
    /// Pixels its parts overlap.
    pub(super) bleed: f64,
}

impl Standing<'_> {
    /// The parts, one per cell. Something on a single cell has one part, which is all of it.
    pub(super) fn pieces(&self, view: ProjectionConfig) -> Vec<Piece> {
        let size = self.footprint.size();
        let from_left = self.footprint.strips_from_left();
        let strips = strip_count(size);
        let (half, quarter) = (view.tile_width / 2.0, view.tile_height / 2.0);
        let step = (if from_left { half } else { -half }, -quarter);
        let (dx, dy) = strip_origin(size, from_left);
        let centre = ScreenPoint {
            x: self.anchor.x + f64::from(dx - dy) * half,
            y: self.anchor.y - f64::from(dx + dy) * quarter,
        };
        let mut pieces = Vec::new();
        for index in 0..strips {
            let strip = footprint_band(self.layout, centre, step, index, strips, self.bleed);
            let Some(strip) = strip else {
                continue;
            };
            let cells = strip_cells(size, from_left, index);
            let row = |(dx, dy): (i32, i32)| self.anchor.y - f64::from(dx + dy) * quarter;
            for (at, &cell) in cells.iter().enumerate() {
                let top = (at + 1 < cells.len()).then(|| row(cell) - quarter);
                let bottom = (at > 0).then(|| row(cell) + quarter);
                if let Some(band) = band_rows(strip, top, bottom, self.bleed) {
                    let (x, y) = (f64::from(cell.0), f64::from(cell.1));
                    pieces.push(((self.cell.0 + x, self.cell.1 + y), band));
                }
            }
        }
        pieces
    }

    /// Whether it hides `subject`: one of its parts is in front and covers enough of it.
    pub(super) fn hides(
        &self,
        config: &OcclusionConfig,
        subject: &Occludee,
        layer: i32,
        view: ProjectionConfig,
    ) -> bool {
        if cover_share(subject.area, self.layout) <= 0.0 {
            return false;
        }
        let whole = self.footprint.cell_count() == 1;
        self.pieces(view).into_iter().any(|((x, y), band)| {
            let area = if whole {
                Some(self.layout)
            } else {
                bounding_layout(band.corners())
            };
            let key = scene_key(x, y, self.elevation, layer, view.tile_height);
            area.is_some_and(|area| {
                let share = match self.mask {
                    Some(mask) => mask.share_over(subject.area, self.layout, area),
                    None => cover_share(subject.area, area),
                };
                subject.hidden_by_with(config, key, share)
            })
        })
    }
}

#[cfg(test)]
#[path = "standing.test.rs"]
mod tests;
