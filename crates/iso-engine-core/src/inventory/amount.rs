use serde::{Deserialize, Serialize};

/// Units of one item: what something costs, or what it gives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemAmount {
    /// Its id in the game.
    pub item: String,
    /// How many.
    pub amount: u32,
}

impl ItemAmount {
    /// So many units of `item`.
    pub fn new(item: impl Into<String>, amount: u32) -> Self {
        Self {
            item: item.into(),
            amount,
        }
    }
}

/// Says how many units of an item share a slot. A closure from the id to that number is one.
pub trait StackLimits {
    /// Most units of `item` in one slot, or `None` if the game has no such item.
    fn stack_of(&self, item: &str) -> Option<u32>;
}

impl<F: Fn(&str) -> Option<u32>> StackLimits for F {
    fn stack_of(&self, item: &str) -> Option<u32> {
        self(item)
    }
}

#[cfg(test)]
#[path = "amount.test.rs"]
mod tests;
