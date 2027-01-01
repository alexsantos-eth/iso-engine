use std::cmp::Reverse;
use std::collections::HashSet;

use super::config::ChunkRadii;
use crate::grid::{ChunkCoord, chunks_around};

/// The chunks a set of focuses asks for.
pub(super) struct StreamTargets {
    radii: ChunkRadii,
    focus: Vec<ChunkCoord>,
    needed: Vec<ChunkCoord>,
    ahead: Vec<ChunkCoord>,
}

impl StreamTargets {
    /// Nothing is asked for until there is a focus.
    pub(super) fn new(radii: ChunkRadii) -> Self {
        Self {
            radii: radii.normalized(),
            focus: Vec::new(),
            needed: Vec::new(),
            ahead: Vec::new(),
        }
    }

    /// The radii in use, normalized.
    pub(super) fn radii(&self) -> ChunkRadii {
        self.radii
    }

    /// The focus chunks.
    pub(super) fn focus(&self) -> &[ChunkCoord] {
        &self.focus
    }

    /// Chunks to show, nearest first.
    pub(super) fn needed(&self) -> &[ChunkCoord] {
        &self.needed
    }

    /// Chunks to discover, nearest first: the needed ones and those ahead of them.
    pub(super) fn ahead(&self) -> &[ChunkCoord] {
        &self.ahead
    }

    /// Moves the focus; nothing is worked out again, nor allocated, when it has not changed.
    pub(super) fn set_focus(&mut self, focus: &[ChunkCoord]) {
        if self.focus == focus {
            return;
        }
        self.focus.clear();
        self.focus.extend_from_slice(focus);
        self.needed = self.within(self.radii.load);
        self.ahead = self.within(self.radii.prefetch);
    }

    /// Whether `coord` is near enough to a focus to stay.
    pub(super) fn keeps(&self, coord: ChunkCoord) -> bool {
        self.focus
            .iter()
            .any(|&focus| distance(focus, coord) <= self.radii.keep)
    }

    /// Order in which chunks are let go: the farthest first.
    pub(super) fn unload_order(&self, coord: ChunkCoord) -> (Reverse<i32>, i32, i32) {
        (Reverse(self.distance(coord)), coord.cx, coord.cy)
    }

    /// Chunks between `coord` and the nearest focus.
    fn distance(&self, coord: ChunkCoord) -> i32 {
        self.focus
            .iter()
            .map(|&focus| distance(focus, coord))
            .min()
            .unwrap_or(i32::MAX)
    }

    /// Every chunk within `radius` of a focus, once each, nearest first.
    fn within(&self, radius: i32) -> Vec<ChunkCoord> {
        let wanted: HashSet<ChunkCoord> = self
            .focus
            .iter()
            .flat_map(|&focus| chunks_around(focus, radius))
            .collect();
        let mut wanted: Vec<_> = wanted.into_iter().collect();
        wanted.sort_by_key(|&coord| (self.distance(coord), coord.cx, coord.cy));
        wanted
    }
}

/// Chunks between two others, counting a diagonal step as one.
fn distance(a: ChunkCoord, b: ChunkCoord) -> i32 {
    (a.cx - b.cx).abs().max((a.cy - b.cy).abs())
}

#[cfg(test)]
#[path = "stream.test.rs"]
mod tests;
