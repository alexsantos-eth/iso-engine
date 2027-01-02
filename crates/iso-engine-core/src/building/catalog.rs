use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::inventory::ItemAmount;

/// Something the player can build.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildEntry<T> {
    /// Its name in the game.
    pub id: String,
    /// What goes up, in the words of the game.
    pub raises: T,
    /// What it costs.
    pub cost: Vec<ItemAmount>,
}

/// A shelf of the list: things that go together.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuildGroup<T> {
    /// Its name in the game.
    pub id: String,
    /// What has to stand near to build any of it, if anything.
    #[serde(default)]
    pub needs: Option<String>,
    /// What is on it.
    pub entries: Vec<BuildEntry<T>>,
}

/// Everything the player can build, by shelves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildCatalog<T> {
    groups: Vec<BuildGroup<T>>,
}

/// What is wrong in a list of things to build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildCatalogError {
    /// An entry that is there twice.
    Repeated(String),
    /// An entry that costs nothing, or none of some item.
    NoPrice(String),
}

impl std::fmt::Display for BuildCatalogError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Repeated(id) => write!(f, "{id} is listed twice"),
            Self::NoPrice(id) => write!(f, "{id} has no price"),
        }
    }
}

impl std::error::Error for BuildCatalogError {}

impl<T> BuildCatalog<T> {
    /// The list of `groups`, once each entry has a name of its own and a price.
    pub fn new(groups: Vec<BuildGroup<T>>) -> Result<Self, BuildCatalogError> {
        let mut seen = HashSet::new();
        for entry in groups.iter().flat_map(|group| &group.entries) {
            if !seen.insert(entry.id.as_str()) {
                return Err(BuildCatalogError::Repeated(entry.id.clone()));
            }
            if entry.cost.is_empty() || entry.cost.iter().any(|part| part.amount == 0) {
                return Err(BuildCatalogError::NoPrice(entry.id.clone()));
            }
        }
        Ok(Self { groups })
    }

    /// The shelves, in their order.
    pub fn groups(&self) -> &[BuildGroup<T>] {
        &self.groups
    }

    /// The entry called `id` and its shelf.
    pub fn entry(&self, id: &str) -> Option<(&BuildGroup<T>, &BuildEntry<T>)> {
        self.groups.iter().find_map(|group| {
            let entry = group.entries.iter().find(|entry| entry.id == id)?;
            Some((group, entry))
        })
    }
}

/// `cost` times `share`, such as what taking something down gives back. At least one of each item.
pub fn share_of(cost: &[ItemAmount], (times, out_of): (u32, u32)) -> Vec<ItemAmount> {
    cost.iter()
        .map(|part| {
            let share = u64::from(part.amount) * u64::from(times) / u64::from(out_of.max(1));
            let amount = u32::try_from(share).unwrap_or(u32::MAX).max(1);
            ItemAmount::new(part.item.clone(), amount)
        })
        .collect()
}

#[cfg(test)]
#[path = "catalog.test.rs"]
mod tests;
