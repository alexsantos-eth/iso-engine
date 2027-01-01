use crate::footprint::Footprint;
use crate::terrain::{Material, TerrainMaterial};

/// A kind of thing the solver can grow, described by the game.
pub trait Blueprint<M: Material = TerrainMaterial> {
    /// The name the rules know it by.
    fn id(&self) -> &str;

    /// The cells it covers from its anchor.
    fn footprint(&self) -> Footprint;

    /// Whether the cell `along` its axis and `across` it may stand on `surface`.
    fn stands_on(&self, surface: M, along: i32, across: i32) -> bool;

    /// Whether the solver may grow it at all.
    fn grows(&self) -> bool {
        true
    }
}

/// A blueprint for games that need nothing else: the same surface under every cell.
#[derive(Clone, Debug, PartialEq)]
pub struct SimpleBlueprint<M = TerrainMaterial> {
    /// The name the rules know it by.
    pub id: String,
    /// The cells it covers from its anchor.
    pub footprint: Footprint,
    /// The surfaces it may stand on.
    pub surfaces: Vec<M>,
}

impl<M: Material> Blueprint<M> for SimpleBlueprint<M> {
    fn id(&self) -> &str {
        &self.id
    }

    fn footprint(&self) -> Footprint {
        self.footprint
    }

    fn stands_on(&self, surface: M, _along: i32, _across: i32) -> bool {
        self.surfaces.contains(&surface)
    }
}

#[cfg(test)]
#[path = "blueprint.test.rs"]
mod tests;
