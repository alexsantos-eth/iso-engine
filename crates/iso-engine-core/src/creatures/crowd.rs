use std::collections::HashSet;

use super::body::Presser;
use super::creature::Creature;
use super::species::Species;
use super::step::step_creature;
use crate::actors::{Ground, Obstacle};
use crate::grid::{ChunkCoord, ChunkGrid, WorldCoord};
use crate::terrain::Material;

/// The creatures of the chunks that are live, in the order of their ids.
#[derive(Clone, Debug)]
pub struct Crowd<S> {
    list: Vec<Creature<S>>,
    chunks: HashSet<ChunkCoord>,
    grid: ChunkGrid,
    threat: Option<WorldCoord>,
    presser: Option<Presser>,
}

impl<S> Default for Crowd<S> {
    fn default() -> Self {
        Self::with_grid(ChunkGrid::DEFAULT)
    }
}

impl<S> Crowd<S> {
    /// An empty crowd in a world of the chunks of `grid`.
    pub fn with_grid(grid: ChunkGrid) -> Self {
        Self {
            list: Vec::new(),
            chunks: HashSet::new(),
            grid,
            threat: None,
            presser: None,
        }
    }

    /// Sets what the shy ones flee from, such as a running player.
    pub fn set_threat(&mut self, threat: Option<WorldCoord>) {
        self.threat = threat;
    }

    /// Sets the body they make way for, such as the player's.
    pub fn set_presser(&mut self, presser: Option<Presser>) {
        self.presser = presser;
    }

    /// A solid body for each creature whose square reaches column `(x, y)`, for an actor to bump into.
    pub fn bodies_on(&self, x: i32, y: i32) -> Vec<Obstacle>
    where
        S: Species,
    {
        let cell = WorldCoord { x, y };
        self.list
            .iter()
            .map(|creature| creature.body())
            .filter(|body| body.covers(cell))
            .map(|body| Obstacle {
                walkable: false,
                height: Some(body.height),
                elevation: Some(body.elevation),
                side: Some(body.side),
                centre: Some(body.centre),
            })
            .collect()
    }

    /// Everybody, in the order of their ids.
    pub fn iter(&self) -> impl Iterator<Item = &Creature<S>> {
        self.list.iter()
    }

    /// How many there are.
    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// Whether there is nobody.
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }
}

impl<S: Species> Crowd<S> {
    /// Brings in those `born` in each new chunk of `live`, lets go of the rest, and says if anyone came or went.
    pub fn sync(
        &mut self,
        live: &[ChunkCoord],
        mut born: impl FnMut(ChunkCoord) -> Vec<Creature<S>>,
    ) -> bool {
        let wanted: HashSet<ChunkCoord> = live.iter().copied().collect();
        let before = self.list.len();
        self.chunks.retain(|chunk| wanted.contains(chunk));
        self.list
            .retain(|creature| wanted.contains(&self.grid.chunk_of(creature.home)));
        let mut changed = self.list.len() != before;
        for &chunk in live {
            if !self.chunks.insert(chunk) {
                continue;
            }
            let young = born(chunk);
            changed |= !young.is_empty();
            self.list.extend(young);
        }
        if changed {
            self.list.sort_by_key(|creature| creature.id);
        }
        changed
    }

    /// Moves everybody on by `ticks` ticks; nobody enters a cell that is `taken` or that another one holds.
    pub fn step<M: Material>(
        &mut self,
        ground: &(impl Ground<M> + ?Sized),
        taken: impl Fn(WorldCoord) -> bool,
        ticks: u32,
    ) {
        for _ in 0..ticks {
            for index in 0..self.list.len() {
                let mut creature = self.list[index];
                creature.fright = self.threat.filter(|threat| creature.fears(*threat));
                creature.shove = self
                    .presser
                    .filter(|presser| creature.body().pressed_by(presser))
                    .map(|presser| presser.at);
                let others = &self.list;
                step_creature(&mut creature, ground, |cell| {
                    taken(cell)
                        || others
                            .iter()
                            .enumerate()
                            .any(|(other, held)| other != index && held.claims(cell))
                });
                self.list[index] = creature;
            }
        }
    }
}

#[cfg(test)]
#[path = "crowd.test.rs"]
mod tests;
