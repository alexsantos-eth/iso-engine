use super::columns::TerrainColumn;
use super::material::{LandSurfaces, Material, TerrainMaterial};
use super::noise::value_noise;
use crate::grid::{ChunkCoord, ChunkGrid, WorldCoord};

/// The elevation of every column of water: the world has a single level of it, however deep the noise would dig.
pub const WATER_LEVEL: i32 = -1;

/// The seed `TerrainConfig::default` generates from; a game normally sets its own.
pub const DEFAULT_SEED: u64 = 937516841;

/// The shape of a generated landscape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerrainConfig {
    /// Repeats a chosen landscape for testing; saved worlds keep materialized chunks.
    pub seed: u64,
    /// Lowest and highest top elevation; zero is the shore, negative is water.
    pub min_elevation: i32,
    /// Highest top elevation.
    pub max_elevation: i32,
    /// Sampling distances in world columns.
    pub height_scale: f64,
    /// Sampling distance of the fine noise, in world columns.
    pub detail_scale: f64,
    /// Higher values produce fewer bare-ground patches.
    pub ground_threshold: f64,
    /// Size of a bare-ground patch, in columns.
    pub ground_scale: f64,
    /// Share of the height the detail noise gives; the broad noise gives the rest of `1.0`.
    pub detail_weight: f64,
    /// Elevation every column of water is laid at, however deep the noise would dig.
    pub water_level: i32,
}

impl Default for TerrainConfig {
    fn default() -> Self {
        Self {
            seed: DEFAULT_SEED,
            min_elevation: -3,
            max_elevation: 4,
            height_scale: 48.0,
            detail_scale: 16.0,
            ground_threshold: 0.74,
            ground_scale: 12.0,
            detail_weight: 0.24,
            water_level: WATER_LEVEL,
        }
    }
}

/// A configuration the generator cannot draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidTerrainConfig;

impl TerrainConfig {
    /// The same configuration, or an error when a value is out of range.
    pub fn validate(self) -> Result<Self, InvalidTerrainConfig> {
        if self.min_elevation < -128
            || self.max_elevation > 128
            || self.min_elevation >= 0
            || self.max_elevation < 1
            || self.min_elevation >= self.max_elevation
            || !self.height_scale.is_finite()
            || self.height_scale < 1.0
            || !self.detail_scale.is_finite()
            || self.detail_scale < 1.0
            || !self.ground_threshold.is_finite()
            || !(0.0..=1.0).contains(&self.ground_threshold)
            || !self.ground_scale.is_finite()
            || self.ground_scale < 1.0
            || !(0.0..=1.0).contains(&self.detail_weight)
            || !(self.min_elevation..0).contains(&self.water_level)
        {
            Err(InvalidTerrainConfig)
        } else {
            Ok(self)
        }
    }
}

/// Draws the landscape of a seed, any column in any order.
#[derive(Clone, Debug)]
pub struct TerrainGenerator<M = TerrainMaterial> {
    config: TerrainConfig,
    surfaces: LandSurfaces<M>,
}

impl TerrainGenerator {
    /// A generator for a valid `config`, laying the engine's own materials.
    pub fn new(config: TerrainConfig) -> Result<Self, InvalidTerrainConfig> {
        Self::with_surfaces(config, LandSurfaces::DEFAULT)
    }
}

impl<M: Material> TerrainGenerator<M> {
    /// A generator for a valid `config`, laying the game's own materials.
    pub fn with_surfaces(
        config: TerrainConfig,
        surfaces: LandSurfaces<M>,
    ) -> Result<Self, InvalidTerrainConfig> {
        Ok(Self {
            config: config.validate()?,
            surfaces,
        })
    }

    /// Height at an absolute world column, independent of chunk traversal order.
    pub fn height_at(&self, coord: WorldCoord) -> i32 {
        let x = f64::from(coord.x);
        let y = f64::from(coord.y);
        let broad = value_noise(self.config.seed, x, y, self.config.height_scale);
        let detail = value_noise(
            self.config.seed ^ 0xa39e_51bf_0d27_6c42,
            x,
            y,
            self.config.detail_scale,
        );
        let value = ((1.0 - self.config.detail_weight) * broad
            + self.config.detail_weight * detail)
            .clamp(0.0, 1.0);
        let span = f64::from(self.config.max_elevation - self.config.min_elevation + 1);
        let elevation = (f64::from(self.config.min_elevation) + (value * span).floor()).clamp(
            f64::from(self.config.min_elevation),
            f64::from(self.config.max_elevation),
        ) as i32;
        if elevation < 0 {
            self.config.water_level
        } else {
            elevation
        }
    }

    /// The column at `coord`: its height, its surface and whether it can be walked.
    pub fn column_at(&self, coord: WorldCoord) -> TerrainColumn<M> {
        let elevation = self.height_at(coord);
        let surface = if elevation < 0 {
            self.surfaces.water
        } else if elevation == 0
            || (elevation == 1
                && [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|(dx, dy)| {
                    self.height_at(WorldCoord {
                        x: coord.x.saturating_add(*dx),
                        y: coord.y.saturating_add(*dy),
                    }) < 0
                }))
        {
            self.surfaces.shore
        } else if value_noise(
            self.config.seed ^ 0x70fa_c41e_392b_9d68,
            f64::from(coord.x),
            f64::from(coord.y),
            self.config.ground_scale,
        ) > self.config.ground_threshold
        {
            self.surfaces.bare
        } else {
            self.surfaces.cover
        };
        TerrainColumn::new(coord, elevation, surface)
    }

    /// Columns in x-major order, including chunk boundaries and signed coordinates.
    pub fn generate_chunk(&self, chunk: ChunkCoord) -> Vec<TerrainColumn<M>> {
        self.generate_chunk_with(ChunkGrid::DEFAULT, chunk)
    }

    /// [`Self::generate_chunk`] for chunks of the game's own size.
    pub fn generate_chunk_with(&self, grid: ChunkGrid, chunk: ChunkCoord) -> Vec<TerrainColumn<M>> {
        grid.columns(chunk)
            .map(|coord| self.column_at(coord))
            .collect()
    }
}

/// A chunk of flat columns at one level, all of the same surface: the ground the maker starts from, laid out.
pub fn flat_chunk<M: Material>(
    chunk: ChunkCoord,
    elevation: i32,
    surface: M,
) -> Vec<TerrainColumn<M>> {
    flat_chunk_with(ChunkGrid::DEFAULT, chunk, elevation, surface)
}

/// [`flat_chunk`] for chunks of the game's own size.
pub fn flat_chunk_with<M: Material>(
    grid: ChunkGrid,
    chunk: ChunkCoord,
    elevation: i32,
    surface: M,
) -> Vec<TerrainColumn<M>> {
    grid.columns(chunk)
        .map(|coord| TerrainColumn::new(coord, elevation, surface))
        .collect()
}

#[cfg(test)]
#[path = "generation.test.rs"]
mod tests;
