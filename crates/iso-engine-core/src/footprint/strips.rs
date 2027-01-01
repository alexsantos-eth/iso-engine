/// Strips a footprint of `size` cells along grid `x` and `y` is drawn in: one per screen column its cells cover.
pub fn strip_count(size: (i32, i32)) -> i32 {
    size.0 + size.1 - 1
}

/// The cell, as an offset from the anchor, at the near end of the first strip.
pub fn strip_origin(size: (i32, i32), from_left: bool) -> (i32, i32) {
    if from_left {
        (0, size.1 - 1)
    } else {
        (size.0 - 1, 0)
    }
}

/// The footprint cell, as an offset from the anchor, that keys the `index`-th strip of the drawing.
pub fn strip_cell(size: (i32, i32), from_left: bool, index: i32) -> (i32, i32) {
    strip_cells(size, from_left, index)
        .last()
        .copied()
        .unwrap_or((0, 0))
}

/// Every footprint cell (offsets from the anchor) in the screen column of the `index`-th strip.
pub fn strip_cells(size: (i32, i32), from_left: bool, index: i32) -> Vec<(i32, i32)> {
    let column = if from_left {
        index - (size.1 - 1)
    } else {
        (size.0 - 1) - index
    };
    let first = column.max(0);
    let last = (size.0 - 1).min(column + size.1 - 1);
    (first..=last).map(|i| (i, i - column)).collect()
}

#[cfg(test)]
#[path = "strips.test.rs"]
mod tests;
