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

/// Plain materials named after what they do, for a game that needs no others.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BasicMaterial {
    /// Water, below the shore.
    Water,
    /// The ground at the shore.
    Shore,
    /// Ground where nothing grows, and what is under every other material.
    Bare,
    /// What covers the rest of the land.
    Cover,
    /// A level road.
    Road,
    /// A flight of steps carrying the road from the level below up to this block's own top.
    Stairs,
}

impl Material for BasicMaterial {
    fn kind(self) -> MaterialKind {
        match self {
            Self::Water => MaterialKind::Liquid,
            Self::Road => MaterialKind::Road,
            Self::Stairs => MaterialKind::Stairs,
            Self::Shore | Self::Bare | Self::Cover => MaterialKind::Solid,
        }
    }

    fn below(self) -> Self {
        match self {
            Self::Water => Self::Water,
            _ => Self::Bare,
        }
    }
}

impl LandSurfaces<BasicMaterial> {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        water: BasicMaterial::Water,
        shore: BasicMaterial::Shore,
        bare: BasicMaterial::Bare,
        cover: BasicMaterial::Cover,
    };
}

impl Default for LandSurfaces<BasicMaterial> {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl RoadSurfaces<BasicMaterial> {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        road: BasicMaterial::Road,
        stairs: BasicMaterial::Stairs,
    };
}

impl Default for RoadSurfaces<BasicMaterial> {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "material.test.rs"]
mod tests;
