/// How the engine treats a material, whatever the game calls it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MaterialKind {
    /// Ground to stand on and to lay roads over.
    Solid,
    /// Fills a column to the bottom: nobody walks on it and no road crosses it.
    Liquid,
    /// A road, which joins the roads beside it.
    Road,
    /// A flight of steps, which carries a road up one block.
    Stairs,
}

/// A set of block materials, usually an enum of the game's own.
pub trait Material: Copy + Eq + std::fmt::Debug {
    /// How the engine treats it.
    fn kind(self) -> MaterialKind;

    /// What fills the column under a top of this material.
    fn below(self) -> Self;

    /// Whether anything may be placed on it.
    fn bears_entities(self) -> bool {
        self.kind() != MaterialKind::Stairs
    }

    /// Share of its acceleration and braking an actor keeps on it: under `1` it is slippery.
    fn grip(self) -> f64 {
        1.0
    }
}

/// The materials the generator lays, by the place they take in the landscape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LandSurfaces<M> {
    /// Columns under the shore.
    pub water: M,
    /// Columns at the shore.
    pub shore: M,
    /// Patches where nothing grows.
    pub bare: M,
    /// Everything else.
    pub cover: M,
}

/// The materials roads are laid with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoadSurfaces<M> {
    /// Level road.
    pub road: M,
    /// Where the road climbs one block.
    pub stairs: M,
}

/// The engine's own materials, for a game that needs no others.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TerrainMaterial {
    /// Water, below the shore.
    Water,
    /// Sand, at the shore.
    Sand,
    /// Bare earth.
    Ground,
    /// Grass.
    Grass,
    /// A road.
    Path,
    /// A flight of steps carrying the road from the level below up to this block's own top.
    Stairs,
    /// A frozen lake in a snowy biome: walkable, and slippery underfoot.
    Ice,
}

impl TerrainMaterial {
    /// Whether anything may stand on a block of this material.
    pub fn bears_entities(self) -> bool {
        !matches!(self, TerrainMaterial::Stairs | TerrainMaterial::Ice)
    }
}

impl Material for TerrainMaterial {
    fn kind(self) -> MaterialKind {
        match self {
            Self::Water => MaterialKind::Liquid,
            Self::Path => MaterialKind::Road,
            Self::Stairs => MaterialKind::Stairs,
            Self::Sand | Self::Ground | Self::Grass | Self::Ice => MaterialKind::Solid,
        }
    }

    fn below(self) -> Self {
        match self {
            Self::Water => Self::Water,
            _ => Self::Ground,
        }
    }

    fn bears_entities(self) -> bool {
        Self::bears_entities(self)
    }

    fn grip(self) -> f64 {
        match self {
            Self::Ice => 0.2,
            _ => 1.0,
        }
    }
}

impl LandSurfaces<TerrainMaterial> {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        water: TerrainMaterial::Water,
        shore: TerrainMaterial::Sand,
        bare: TerrainMaterial::Ground,
        cover: TerrainMaterial::Grass,
    };
}

impl Default for LandSurfaces<TerrainMaterial> {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl RoadSurfaces<TerrainMaterial> {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        road: TerrainMaterial::Path,
        stairs: TerrainMaterial::Stairs,
    };
}

impl Default for RoadSurfaces<TerrainMaterial> {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "material.test.rs"]
mod tests;
