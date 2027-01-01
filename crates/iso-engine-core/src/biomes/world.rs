use super::biome::{Biome, BiomeError, check_biomes};
use crate::terrain::{NoiseField, VariantConfig, VariantPicker, quantile, sorted_samples};

/// The stream of the clusters of each biome; changing it reshuffles them.
const FORMATION_LABEL: &str = "biomes-formations";
/// The stream the regions are cut from; changing it repaints every world.
const FIELD_LABEL: &str = "biomes-field";

/// The size of the regions and of what grows in them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BiomeConfig {
    /// About the width of a region, in columns.
    pub region_scale: f64,
    /// Share of fine noise in the borders, which roughens them.
    pub region_detail: f64,
    /// How the species of a biome gather in clusters.
    pub clusters: VariantConfig,
}

impl BiomeConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        region_scale: 200.0,
        region_detail: 0.0,
        clusters: VariantConfig::DEFAULT,
    };
}

impl Default for BiomeConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The biomes of a world: where each one is and what grows in it.
#[derive(Clone, Debug)]
pub struct WorldBiomes<B> {
    biomes: Vec<B>,
    field: NoiseField,
    /// Where the field hands over from each biome to the next, ascending.
    borders: Vec<f64>,
    clusters: Vec<Option<VariantPicker>>,
}

impl<B: Biome> WorldBiomes<B> {
    /// Lays `biomes` over the world of `seed`.
    pub fn new(seed: u64, biomes: Vec<B>) -> Result<Self, BiomeError> {
        Self::with_config(BiomeConfig::DEFAULT, seed, biomes)
    }

    /// [`new`](Self::new) with regions of the size `config` says.
    pub fn with_config(config: BiomeConfig, seed: u64, biomes: Vec<B>) -> Result<Self, BiomeError> {
        check_biomes(&biomes)?;
        let field = NoiseField::new(seed, FIELD_LABEL, config.region_scale, config.region_detail);
        let samples = sorted_samples(&field);
        let total: f64 = biomes.iter().map(Biome::share).sum();
        let mut covered = 0.0;
        let borders = biomes[..biomes.len() - 1]
            .iter()
            .map(|biome| {
                covered += biome.share() / total;
                quantile(&samples, covered)
            })
            .collect();
        let clusters = biomes
            .iter()
            .map(|biome| clusters_of(seed, biome, config.clusters))
            .collect();
        Ok(Self {
            biomes,
            field,
            borders,
            clusters,
        })
    }

    /// The biomes, in the order they were given.
    pub fn biomes(&self) -> &[B] {
        &self.biomes
    }

    /// The index of the biome that covers column `(x, y)`.
    pub fn biome_index(&self, x: i32, y: i32) -> usize {
        let value = self.field.sample(x, y);
        self.borders
            .iter()
            .position(|border| value < *border)
            .unwrap_or(self.borders.len())
    }

    /// The biome that covers column `(x, y)`.
    pub fn biome(&self, x: i32, y: i32) -> &B {
        &self.biomes[self.biome_index(x, y)]
    }

    /// The index of the species that grows on column `(x, y)`, among those of its biome, if any does.
    pub fn formation(&self, x: i32, y: i32) -> Option<usize> {
        self.clusters[self.biome_index(x, y)].as_ref()?.pick(x, y)
    }

    /// Where `blueprint` grows: the index of each biome that has it, and its index among the species there.
    pub fn species_of(&self, blueprint: &str) -> Vec<(usize, usize)> {
        self.biomes
            .iter()
            .enumerate()
            .filter_map(|(index, biome)| {
                let mut species = biome.species().iter();
                let found = species.position(|one| one.blueprint == blueprint)?;
                Some((index, found))
            })
            .collect()
    }
}

/// The clusters of `biome`, each of one species, or `None` when it grows nothing.
fn clusters_of<B: Biome>(seed: u64, biome: &B, config: VariantConfig) -> Option<VariantPicker> {
    let total: f64 = biome.species().iter().map(|one| one.weight).sum();
    let chances: Vec<f64> = biome
        .species()
        .iter()
        .map(|one| biome.coverage() * one.weight / total)
        .collect();
    let label = format!("{FORMATION_LABEL}:{}", biome.id());
    VariantPicker::with_config(config, seed, &label, &chances)
}

#[cfg(test)]
#[path = "world.test.rs"]
mod tests;
