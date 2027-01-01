use super::creature::Creature;
use super::species::Species;
use super::step::can_settle_on;
use crate::actors::Ground;
use crate::grid::{ChunkCoord, ChunkGrid, LocalCoord, WorldCoord, cell_key};
use crate::random::RandomStream;
use crate::terrain::{Material, TerrainColumn, derive_seed, noise::lattice_at};

/// How many creatures of a species each chunk gives birth to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BirthRule {
    /// Name of its stream: two species with the same one try the same cells.
    pub label: &'static str,
    /// Cells of a chunk tried as a home.
    pub tries: i32,
    /// Most of them born in one chunk.
    pub per_chunk: usize,
    /// Share of the cells tried that get one, if they suit it.
    pub chance: f64,
    /// Bits set on its ids, over the 42 of the cell, so that no two species share one.
    pub id_bits: u64,
    /// The chunks of the world.
    pub grid: ChunkGrid,
}

/// Tall things a home needs around it, such as the trees of a wood.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cover {
    /// Cells with something tall it needs; `0` asks for none.
    pub cells: usize,
    /// How far they count, in cells along either axis.
    pub reach: i32,
    /// Blocks from which something solid is tall.
    pub height: f64,
}

impl BirthRule {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        label: "creatures",
        tries: 48,
        per_chunk: 2,
        chance: 0.1,
        id_bits: 0,
        grid: ChunkGrid::DEFAULT,
    };

    /// The creatures of `species` at home in `chunk`, on the free and dry columns that `suits` accepts.
    pub fn births<S: Species, M: Material>(
        &self,
        seed: u64,
        chunk: ChunkCoord,
        ground: &(impl Ground<M> + ?Sized),
        species: S,
        suits: impl Fn(WorldCoord, &TerrainColumn<M>) -> bool,
    ) -> Vec<Creature<S>> {
        let stream = lattice_at(
            derive_seed(seed, self.label),
            i64::from(chunk.cx),
            i64::from(chunk.cy),
        );
        let mut random = RandomStream::new(stream.to_bits());
        let size = self.grid.size();
        let side = f64::from(size);
        let mut born: Vec<Creature<S>> = Vec::new();
        for _ in 0..self.tries {
            if born.len() >= self.per_chunk {
                break;
            }
            let local = LocalCoord {
                lx: ((random.roll() * side) as i32).min(size - 1),
                ly: ((random.roll() * side) as i32).min(size - 1),
            };
            let chance = random.roll();
            let home = self.grid.world_of(chunk, local);
            if chance >= self.chance || born.iter().any(|other| other.home == home) {
                continue;
            }
            if !can_settle_on(ground, home, None) {
                continue;
            }
            let (Some(column), Ok(key)) = (ground.column_at(home.x, home.y), cell_key(home)) else {
                continue;
            };
            if !suits(home, &column) {
                continue;
            }
            let id = key.as_u64() | self.id_bits;
            born.push(Creature::new(species, id, home, column.elevation));
        }
        born
    }
}

impl Cover {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        cells: 4,
        reach: 3,
        height: 1.5,
    };

    /// Whether enough tall things stand around `home`.
    pub fn stands_around<M: Material>(
        &self,
        ground: &(impl Ground<M> + ?Sized),
        home: WorldCoord,
    ) -> bool {
        let around = -self.reach..=self.reach;
        let tall = around
            .clone()
            .flat_map(|dx| around.clone().map(move |dy| (home.x + dx, home.y + dy)))
            .filter(|&(x, y)| {
                ground.obstacles_at(x, y).iter().any(|obstacle| {
                    !obstacle.walkable && obstacle.height.is_some_and(|h| h >= self.height)
                })
            });
        tall.take(self.cells).count() == self.cells
    }
}

impl Default for BirthRule {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Default for Cover {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "births.test.rs"]
mod tests;
