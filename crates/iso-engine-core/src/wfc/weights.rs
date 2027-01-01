use super::blueprint::Blueprint;
use super::rules::{ClusterRule, WfcConfig, WfcRules};
use crate::terrain::{Material, TerrainColumn, derive_seed, noise};

/// The stream the clumps of each rule are cut from; changing it reshuffles them.
const CLUSTER_LABEL: &str = "wfc-placement:cluster";

/// How heavy each blueprint is on each column.
pub(super) struct Weights {
    base: Vec<f64>,
    /// The base times the multipliers of the game, by column and blueprint.
    pub(super) scaled: Option<Vec<Vec<f64>>>,
    clumps: Vec<Vec<f64>>,
    clump_of: Vec<Option<usize>>,
}

impl Weights {
    /// The weights `rules` gives to `blueprints` over `columns`.
    pub(super) fn of<M: Material, B: Blueprint<M>>(
        columns: &[TerrainColumn<M>],
        blueprints: &[B],
        rules: &WfcRules,
        seed: u64,
        config: &WfcConfig,
    ) -> Self {
        let mut clusters: Vec<(&String, &ClusterRule)> = rules.clusters.iter().collect();
        clusters.sort_by_key(|(key, _)| *key);
        let clump_of = blueprints
            .iter()
            .map(|blueprint| {
                let id = blueprint.id();
                clusters
                    .iter()
                    .rposition(|(_, rule)| rule.members.iter().any(|member| member == id))
            })
            .collect();
        let clumps = clusters
            .iter()
            .map(|(key, rule)| {
                let stream = derive_seed(seed, &format!("{CLUSTER_LABEL}:{key}"));
                columns
                    .iter()
                    .map(|column| {
                        let (x, y) = (f64::from(column.coord.x), f64::from(column.coord.y));
                        let value = noise::value_noise(stream, x, y, rule.scale);
                        rule.factor(value, config.cluster_edge)
                    })
                    .collect()
            })
            .collect();
        Self {
            base: blueprints
                .iter()
                .map(|blueprint| rules.weight_of(blueprint.id()))
                .collect(),
            scaled: None,
            clumps,
            clump_of,
        }
    }

    /// Multiplies the weight of each blueprint on each of `cells` columns by what `multiplier` says.
    pub(super) fn scale(&mut self, cells: usize, multiplier: impl Fn(usize, usize) -> f64) {
        let scaled = (0..cells)
            .map(|cell| {
                let weights = self.base.iter().enumerate();
                weights
                    .map(|(kind, weight)| weight * multiplier(cell, kind))
                    .collect()
            })
            .collect();
        self.scaled = Some(scaled);
    }

    /// The weight of a blueprint before any place changes it.
    pub(super) fn base(&self, kind: usize) -> f64 {
        self.base[kind]
    }

    /// The weight of the blueprint `kind` on the column `cell`.
    pub(super) fn at(&self, cell: usize, kind: usize) -> f64 {
        let weight = match &self.scaled {
            Some(scaled) => scaled[cell][kind],
            None => self.base[kind],
        };
        match self.clump_of[kind] {
            Some(rule) => weight * self.clumps[rule][cell],
            None => weight,
        }
    }
}

#[cfg(test)]
#[path = "weights.test.rs"]
mod tests;
