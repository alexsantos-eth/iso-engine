use std::collections::HashSet;

/// A species a biome grows, and how common it is among the others.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct Species {
    /// The id of its blueprint.
    pub blueprint: String,
    /// How common it is, next to the other species; more than zero.
    pub weight: f64,
}

/// A region of the world with a nature of its own, described by the game.
pub trait Biome {
    /// Its name, which also seeds its clusters.
    fn id(&self) -> &str;

    /// How much of the world it covers, next to the shares of the others.
    fn share(&self) -> f64;

    /// Share of its columns where something grows, in `(0, 1]`.
    fn coverage(&self) -> f64;

    /// What grows there; nothing does when it is empty.
    fn species(&self) -> &[Species];
}

/// Why a set of biomes cannot be used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BiomeError {
    /// There is no biome at all.
    NoBiomes,
    /// A biome has no name.
    EmptyId,
    /// Two biomes have the same name.
    DuplicateId {
        /// The name.
        id: String,
    },
    /// A share is not a positive, finite number.
    InvalidShare {
        /// The biome.
        id: String,
    },
    /// A coverage is not in `(0, 1]`.
    InvalidCoverage {
        /// The biome.
        id: String,
    },
    /// The weight of a species is not a positive, finite number.
    InvalidWeight {
        /// The biome.
        biome: String,
        /// The species.
        blueprint: String,
    },
    /// The game does not have the blueprint of a species.
    UnknownBlueprint {
        /// The biome.
        biome: String,
        /// The missing blueprint.
        blueprint: String,
    },
}

impl std::fmt::Display for BiomeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoBiomes => write!(f, "there are no biomes"),
            Self::EmptyId => write!(f, "a biome has an empty id"),
            Self::DuplicateId { id } => write!(f, "two biomes are called {id}"),
            Self::InvalidShare { id } => {
                write!(
                    f,
                    "the share of biome {id} must be a positive, finite number"
                )
            }
            Self::InvalidCoverage { id } => {
                write!(f, "the coverage of biome {id} must be in (0, 1]")
            }
            Self::InvalidWeight { biome, blueprint } => write!(
                f,
                "the weight of {blueprint} in biome {biome} must be a positive, finite number"
            ),
            Self::UnknownBlueprint { biome, blueprint } => write!(
                f,
                "biome {biome} grows {blueprint}, which the game does not have"
            ),
        }
    }
}

impl std::error::Error for BiomeError {}

/// Checks that `biomes` make a world.
pub fn check_biomes<B: Biome>(biomes: &[B]) -> Result<(), BiomeError> {
    if biomes.is_empty() {
        return Err(BiomeError::NoBiomes);
    }
    let positive = |value: f64| value.is_finite() && value > 0.0;
    let mut seen = HashSet::new();
    for biome in biomes {
        let id = || biome.id().to_owned();
        if biome.id().is_empty() {
            return Err(BiomeError::EmptyId);
        }
        if !seen.insert(biome.id()) {
            return Err(BiomeError::DuplicateId { id: id() });
        }
        if !positive(biome.share()) {
            return Err(BiomeError::InvalidShare { id: id() });
        }
        if !positive(biome.coverage()) || biome.coverage() > 1.0 {
            return Err(BiomeError::InvalidCoverage { id: id() });
        }
        if let Some(species) = biome.species().iter().find(|one| !positive(one.weight)) {
            return Err(BiomeError::InvalidWeight {
                biome: id(),
                blueprint: species.blueprint.clone(),
            });
        }
    }
    Ok(())
}

/// Checks that every species of `biomes` is one of the blueprints `known` to the game.
pub fn check_species<B: Biome>(biomes: &[B], known: &[&str]) -> Result<(), BiomeError> {
    let known: HashSet<&str> = known.iter().copied().collect();
    for biome in biomes {
        let mut species = biome.species().iter();
        if let Some(missing) = species.find(|one| !known.contains(one.blueprint.as_str())) {
            return Err(BiomeError::UnknownBlueprint {
                biome: biome.id().to_owned(),
                blueprint: missing.blueprint.clone(),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "biome.test.rs"]
mod tests;
