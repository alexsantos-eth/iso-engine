use crate::grid::WorldCoord;

/// A place for one building.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lot {
    /// Its corner nearest to the viewer.
    pub anchor: WorldCoord,
    /// Its side, in columns.
    pub span: i32,
    /// The zone it is in, by its place in [`SettlementConfig::zones`](super::SettlementConfig::zones).
    pub zone: usize,
    /// The corner of its block nearest to the viewer.
    pub block: WorldCoord,
    /// Which of the [`musts`](super::SettlementConfig::musts) it is kept for, if any.
    pub must: Option<usize>,
}

impl Lot {
    /// Its columns, row by row.
    pub fn cells(&self) -> impl Iterator<Item = WorldCoord> {
        let Self { anchor, span, .. } = *self;
        (0..span).flat_map(move |dy| {
            (0..span).map(move |dx| WorldCoord {
                x: anchor.x + dx,
                y: anchor.y + dy,
            })
        })
    }

    /// Where something of `size` goes to stand at the back of it, away from the viewer, if it fits.
    pub fn back(&self, size: (i32, i32)) -> Option<WorldCoord> {
        (size.0 <= self.span && size.1 <= self.span).then(|| WorldCoord {
            x: self.anchor.x + self.span - size.0,
            y: self.anchor.y + self.span - size.1,
        })
    }
}

#[cfg(test)]
#[path = "lot.test.rs"]
mod tests;
