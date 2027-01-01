use std::collections::HashSet;

use super::blueprint::Blueprint;
use super::ground::{Ground, level_of};
use super::rules::{WfcConfig, WfcRules};
use super::weights::Weights;
use crate::grid::WorldCoord;
use crate::terrain::{Material, TerrainColumn, TerrainMaterial, derive_seed, noise};

/// The stream each cell rolls from; changing it grows another world from the same seed.
const ROLL_LABEL: &str = "wfc-placement:roll";

/// What a solve reads; it must be the same in every step.
#[derive(Debug)]
pub struct WfcInput<'a, B, M = TerrainMaterial> {
    /// The terrain of the chunk.
    pub columns: &'a [TerrainColumn<M>],
    /// Everything that could grow.
    pub blueprints: &'a [B],
    /// How often each one does.
    pub rules: &'a WfcRules,
    /// The seed of the world.
    pub seed: u64,
    /// How the solver works.
    pub config: WfcConfig,
}

impl<B, M> Clone for WfcInput<'_, B, M> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<B, M> Copy for WfcInput<'_, B, M> {}

/// Something the solve grew.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grown {
    /// The index of its blueprint.
    pub blueprint: usize,
    /// Its anchor, the lowest corner of its footprint.
    pub anchor: WorldCoord,
    /// The level it stands on.
    pub elevation: i32,
}

/// The most of each blueprint or family a chunk may grow, and how many it has.
struct Caps {
    limits: Vec<f64>,
    counts: Vec<f64>,
    members: Vec<Vec<usize>>,
}

impl Caps {
    /// The caps of `rules`, sorted by key so that they always come in the same order.
    fn of<M: Material, B: Blueprint<M>>(blueprints: &[B], rules: &WfcRules) -> Self {
        let mut entries: Vec<(&String, &f64)> = rules.max_per_chunk.iter().collect();
        entries.sort_by_key(|(key, _)| *key);
        let members = entries
            .iter()
            .map(|(key, _)| {
                let names = rules
                    .families
                    .get(*key)
                    .map_or(std::slice::from_ref(*key), Vec::as_slice);
                blueprints
                    .iter()
                    .enumerate()
                    .filter(|(_, blueprint)| names.iter().any(|name| name == blueprint.id()))
                    .map(|(index, _)| index)
                    .collect()
            })
            .collect();
        Self {
            limits: entries.iter().map(|(_, limit)| **limit).collect(),
            counts: vec![0.0; entries.len()],
            members,
        }
    }

    /// Counts one more of `blueprint` and returns the members of every cap it fills.
    fn count(&mut self, blueprint: usize) -> Vec<usize> {
        let mut full = Vec::new();
        for (cap, members) in self.members.iter().enumerate() {
            if members.contains(&blueprint) {
                self.counts[cap] += 1.0;
                if self.counts[cap] >= self.limits[cap] {
                    full.extend_from_slice(members);
                }
            }
        }
        full
    }
}

/// Where a solve is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// Listing where the blueprint of this index could stand.
    Candidates(usize),
    /// Deciding cells.
    Collapse,
    /// Nothing is left to decide.
    Done,
}

/// The solve of one chunk, in steps that can be spread over frames.
pub struct WfcSolve {
    ground: Ground,
    weights: Weights,
    caps: Caps,
    excluded: Vec<bool>,
    occupied: Vec<bool>,
    possible: Vec<Vec<usize>>,
    decided: Vec<bool>,
    grown: Vec<Option<Grown>>,
    reach: i32,
    stage: Stage,
}

impl WfcSolve {
    /// A solve of `input` on empty ground.
    #[must_use]
    pub fn new<M: Material, B: Blueprint<M>>(input: WfcInput<'_, B, M>) -> Self {
        let cells = input.columns.len();
        let (blueprints, rules) = (input.blueprints, input.rules);
        let reach = blueprints
            .iter()
            .map(|blueprint| {
                blueprint
                    .footprint()
                    .length()
                    .max(blueprint.footprint().width())
            })
            .max()
            .unwrap_or(1);
        Self {
            ground: Ground::of(input.columns),
            weights: Weights::of(input.columns, blueprints, rules, input.seed, &input.config),
            caps: Caps::of(blueprints, rules),
            excluded: blueprints
                .iter()
                .map(|blueprint| !blueprint.grows())
                .collect(),
            occupied: vec![false; cells],
            possible: vec![Vec::new(); cells],
            decided: vec![false; cells],
            grown: vec![None; cells],
            reach: reach.max(input.config.same_kind_gap),
            stage: Stage::Candidates(0),
        }
    }

    /// Leaves out the columns `taken` says something already stands on.
    #[must_use]
    pub fn with_occupied<B, M>(
        mut self,
        input: WfcInput<'_, B, M>,
        taken: impl Fn(WorldCoord) -> bool,
    ) -> Self {
        self.occupied = input
            .columns
            .iter()
            .map(|column| taken(column.coord))
            .collect();
        self
    }

    /// Leaves out the blueprints marked in `excluded`, by index, such as those something else places.
    #[must_use]
    pub fn with_excluded(mut self, excluded: &[bool]) -> Self {
        for (kind, out) in self.excluded.iter_mut().zip(excluded) {
            *kind |= out;
        }
        self
    }

    /// Multiplies the weight of each blueprint on each column, both by index, such as in a village.
    #[must_use]
    pub fn with_multipliers(mut self, multiplier: impl Fn(usize, usize) -> f64) -> Self {
        self.weights.scale(self.occupied.len(), multiplier);
        self
    }

    /// Whether everything is decided.
    #[must_use]
    pub fn is_done(&self) -> bool {
        self.stage == Stage::Done
    }

    /// Does one step of the work with the `input` it began with, and returns whether it is done.
    pub fn advance<M: Material, B: Blueprint<M>>(&mut self, input: WfcInput<'_, B, M>) -> bool {
        match self.stage {
            Stage::Candidates(kind) if kind < input.blueprints.len() => {
                self.list_candidates(input, kind);
                self.stage = Stage::Candidates(kind + 1);
            }
            Stage::Candidates(_) => self.stage = Stage::Collapse,
            Stage::Collapse => {
                for _ in 0..input.config.cells_per_step.max(1) {
                    if !self.decide_cell(input) {
                        self.stage = Stage::Done;
                        break;
                    }
                }
            }
            Stage::Done => {}
        }
        self.is_done()
    }

    /// Adds the blueprint `kind` to every cell it could be anchored on.
    fn list_candidates<M: Material, B: Blueprint<M>>(
        &mut self,
        input: WfcInput<'_, B, M>,
        kind: usize,
    ) {
        if self.excluded[kind] || self.weights.base(kind) <= 0.0 {
            return;
        }
        let blueprint = &input.blueprints[kind];
        let mut cells = Vec::with_capacity(blueprint.footprint().cell_count());
        for (cell, column) in input.columns.iter().enumerate() {
            let fits = self.weights.at(cell, kind) > 0.0
                && self
                    .ground
                    .footprint(input.columns, column.coord, blueprint, &mut cells)
                && !cells.iter().any(|&index| self.occupied[index])
                && level_of(input.columns, &cells).is_some();
            if fits {
                self.possible[cell].push(kind);
            }
        }
    }

    /// The first undecided cell among those with the fewest possibilities.
    fn next_cell(&self) -> Option<usize> {
        self.possible
            .iter()
            .enumerate()
            .filter(|(cell, possible)| !self.decided[*cell] && !possible.is_empty())
            .min_by_key(|(_, possible)| possible.len())
            .map(|(cell, _)| cell)
    }

    /// Rolls what grows on one more cell; returns `false` when none is left.
    fn decide_cell<M: Material, B: Blueprint<M>>(&mut self, input: WfcInput<'_, B, M>) -> bool {
        let Some(cell) = self.next_cell() else {
            return false;
        };
        self.decided[cell] = true;
        let anchor = input.columns[cell].coord;
        let Some(kind) = self.roll(cell, anchor, input) else {
            return true;
        };
        let blueprint = &input.blueprints[kind];
        let mut cells = Vec::new();
        self.ground
            .footprint(input.columns, anchor, blueprint, &mut cells);
        self.grown[cell] = level_of(input.columns, &cells).map(|elevation| Grown {
            blueprint: kind,
            anchor,
            elevation,
        });
        for &index in &cells {
            self.decided[index] = true;
        }
        let full = self.caps.count(kind);
        if !full.is_empty() {
            for possible in &mut self.possible {
                possible.retain(|other| !full.contains(other));
            }
        }
        let claimed: HashSet<WorldCoord> =
            blueprint.footprint().cells(anchor).into_iter().collect();
        self.clear_around(input, &claimed, kind);
        true
    }

    /// Rolls one of the possibilities of `cell`, or nothing, by their weights.
    fn roll<B, M>(&self, cell: usize, at: WorldCoord, input: WfcInput<'_, B, M>) -> Option<usize> {
        let possible = &self.possible[cell];
        let heavy: f64 = possible
            .iter()
            .map(|&kind| self.weights.at(cell, kind))
            .sum();
        let stream = derive_seed(input.seed, ROLL_LABEL);
        let mut left = noise::lattice_at(stream, i64::from(at.x), i64::from(at.y))
            * (heavy + input.rules.empty_weight);
        for &kind in possible {
            let weight = self.weights.at(cell, kind);
            if left < weight {
                return Some(kind);
            }
            left -= weight;
        }
        None
    }

    /// Takes away the possibilities that would step on `claimed`, or stand too close to the same `kind`.
    fn clear_around<M: Material, B: Blueprint<M>>(
        &mut self,
        input: WfcInput<'_, B, M>,
        claimed: &HashSet<WorldCoord>,
        kind: usize,
    ) {
        let gap = input.config.same_kind_gap;
        let near = |cell: WorldCoord| {
            claimed
                .iter()
                .any(|other| (cell.x - other.x).abs() <= gap && (cell.y - other.y).abs() <= gap)
        };
        let reach = self.reach + gap;
        for (cell, possible) in self.possible.iter_mut().enumerate() {
            let anchor = input.columns[cell].coord;
            let close = claimed.iter().any(|other| {
                (anchor.x - other.x).abs() <= reach && (anchor.y - other.y).abs() <= reach
            });
            if self.decided[cell] || possible.is_empty() || !close {
                continue;
            }
            possible.retain(|&other| {
                !input.blueprints[other]
                    .footprint()
                    .cells(anchor)
                    .into_iter()
                    .any(|at| claimed.contains(&at) || (other == kind && near(at)))
            });
        }
    }

    /// What the solve grew, in the order of the columns.
    #[must_use]
    pub fn finish(self) -> Vec<Grown> {
        self.grown.into_iter().flatten().collect()
    }
}

/// Solves `input` at once on empty ground.
pub fn solve_chunk<M: Material, B: Blueprint<M>>(input: WfcInput<'_, B, M>) -> Vec<Grown> {
    let mut solve = WfcSolve::new(input);
    while !solve.advance(input) {}
    solve.finish()
}

#[cfg(test)]
#[path = "solve.test.rs"]
mod tests;
