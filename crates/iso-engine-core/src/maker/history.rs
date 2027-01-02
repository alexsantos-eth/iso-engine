use std::collections::VecDeque;

use super::{Dressing, EditableWorld};
use crate::grid::{ChunkCoord, WorldCoord};
use crate::world::PlacedChunk;

/// A chunk and what it had.
type Kept<W> = (
    ChunkCoord,
    PlacedChunk<<W as EditableWorld>::Entity, <W as EditableWorld>::Material>,
);

/// How some chunks of a world were before they were changed.
pub struct MakerStep<W: EditableWorld> {
    chunks: Vec<Kept<W>>,
    dressing: Dressing,
}

impl<W: EditableWorld> MakerStep<W> {
    /// A step of `world` as it is, without any chunk yet.
    pub fn new(world: &W) -> Self {
        Self {
            chunks: Vec::new(),
            dressing: world.dressing().clone(),
        }
    }

    /// Keeps the chunk of `cell` as it is now, unless the step has it already.
    pub fn keep(&mut self, world: &W, cell: WorldCoord) {
        let chunk = world.chunk_of(cell);
        if self.chunks.iter().all(|(kept, _)| *kept != chunk)
            && let Some(contents) = world.contents(chunk)
        {
            self.chunks.push((chunk, contents));
        }
    }

    /// Puts `world` back as it was, and says which chunks that changed.
    pub fn restore(self, world: &mut W) -> Vec<ChunkCoord> {
        *world.dressing_mut() = self.dressing;
        let restored = self.chunks.into_iter().filter_map(|(chunk, contents)| {
            let is_there = world.put_back(chunk, contents);
            is_there.then_some(chunk)
        });
        restored.collect()
    }
}

/// The steps that can be taken back, up to a limit.
pub struct History<W: EditableWorld> {
    steps: VecDeque<MakerStep<W>>,
    limit: usize,
}

impl<W: EditableWorld> History<W> {
    /// A history of no more than `limit` steps.
    pub const fn new(limit: usize) -> Self {
        Self {
            steps: VecDeque::new(),
            limit,
        }
    }

    /// Adds a step, and forgets the oldest one if there is no room.
    pub fn record(&mut self, step: MakerStep<W>) {
        self.steps.push_back(step);
        if self.steps.len() > self.limit {
            self.steps.pop_front();
        }
    }

    /// Takes the last step out, to restore it.
    pub fn undo(&mut self) -> Option<MakerStep<W>> {
        self.steps.pop_back()
    }

    /// How many steps can be taken back.
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Whether there is nothing to take back.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
}

#[cfg(test)]
#[path = "history.test.rs"]
mod tests;
