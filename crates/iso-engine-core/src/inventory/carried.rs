use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{Belt, Inventory, ItemStack, StackLimits};

/// Everything a player carries.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Carried {
    /// What is in the slots.
    pub inventory: Inventory,
    /// What is apart from them.
    pub belt: Belt,
}

/// What was read from a save.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestoredCarried {
    /// What the player carries.
    pub carried: Carried,
    /// Ids left out because the game no longer has them, in the order they were met.
    pub dropped: Vec<String>,
}

/// Where a save keeps what is carried: a part of its `systems`, with a version of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CarriedFormat {
    /// Its key in `systems`.
    pub part: &'static str,
    /// The version that is written, and the only one that is read.
    pub version: u32,
}

#[derive(Serialize, Deserialize)]
struct RawPart {
    version: u32,
    slots: Vec<Option<ItemStack>>,
    tools: Vec<String>,
}

impl CarriedFormat {
    /// The part `inventory`, in its version 1.
    pub const DEFAULT: Self = Self {
        part: "inventory",
        version: 1,
    };

    /// `systems` with what is carried written in it. Its other parts stay as they are.
    pub fn write(&self, mut systems: Value, carried: &Carried) -> Value {
        let part = json!(RawPart {
            version: self.version,
            slots: carried.inventory.slots().to_vec(),
            tools: carried.belt.carried().to_vec(),
        });
        match systems.as_object_mut() {
            Some(parts) => {
                parts.insert(self.part.to_owned(), part);
                systems
            }
            None => json!({ self.part: part }),
        }
    }

    /// What `systems` says is carried, in `capacity` slots. `None` if it says nothing that can be read.
    pub fn read(
        &self,
        systems: &Value,
        capacity: usize,
        limits: &impl StackLimits,
        is_known: impl Fn(&str) -> bool,
    ) -> Option<RestoredCarried> {
        let part = RawPart::deserialize(systems.get(self.part)?).ok()?;
        if part.version != self.version {
            return None;
        }
        let (inventory, mut dropped) = Inventory::restore(capacity, part.slots, limits);
        let (belt, unknown) = Belt::restore(part.tools, is_known);
        dropped.extend(unknown);
        Some(RestoredCarried {
            carried: Carried { inventory, belt },
            dropped,
        })
    }
}

impl Default for CarriedFormat {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "carried.test.rs"]
mod tests;
