use serde::{Deserialize, Serialize};

use super::{ItemAmount, StackLimits};

/// Slots of an inventory whose game asks for no other number.
pub const DEFAULT_SLOTS: usize = 12;

/// Units of one item in one slot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemStack {
    /// Its id in the game.
    pub item: String,
    /// How many, never none.
    pub count: u32,
}

/// A fixed row of slots; an empty slot is `None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inventory {
    slots: Vec<Option<ItemStack>>,
}

impl Inventory {
    /// An empty inventory of `capacity` slots.
    pub fn new(capacity: usize) -> Self {
        Self {
            slots: vec![None; capacity],
        }
    }

    /// A saved inventory in `capacity` slots, and the items left out because the game no longer has them.
    pub fn restore(
        capacity: usize,
        saved: Vec<Option<ItemStack>>,
        limits: &impl StackLimits,
    ) -> (Self, Vec<String>) {
        let mut inventory = Self::new(capacity);
        let mut dropped = Vec::new();
        for (slot, stack) in inventory.slots.iter_mut().zip(saved) {
            let Some(mut stack) = stack else { continue };
            match limits.stack_of(&stack.item) {
                Some(limit) if stack.count > 0 => {
                    stack.count = stack.count.min(limit);
                    *slot = Some(stack);
                }
                Some(_) => {}
                None => dropped.push(stack.item),
            }
        }
        (inventory, dropped)
    }

    /// Number of slots.
    pub fn capacity(&self) -> usize {
        self.slots.len()
    }

    /// The slots in order.
    pub fn slots(&self) -> &[Option<ItemStack>] {
        &self.slots
    }

    /// Units of `item` across every slot.
    pub fn count(&self, item: &str) -> u32 {
        self.slots
            .iter()
            .flatten()
            .filter(|stack| stack.item == item)
            .map(|stack| stack.count)
            .sum()
    }

    /// Puts `amount` units of `item` away, in its own stacks first. Returns how many did not fit.
    pub fn add(&mut self, item: &str, amount: u32, limits: &impl StackLimits) -> u32 {
        self.add_with_slots(item, amount, limits, |_, _| {})
    }

    /// Like [`add`](Self::add), and tells `placed` each slot and the units that went into it.
    pub fn add_with_slots(
        &mut self,
        item: &str,
        amount: u32,
        limits: &impl StackLimits,
        mut placed: impl FnMut(usize, u32),
    ) -> u32 {
        let Some(limit) = limits.stack_of(item) else {
            return amount;
        };
        let mut left = amount;
        for (slot, stack) in self.slots.iter_mut().enumerate() {
            if left == 0 {
                break;
            }
            if let Some(stack) = stack
                && stack.item == item
                && stack.count < limit
            {
                let moved = left.min(limit - stack.count);
                stack.count += moved;
                left -= moved;
                placed(slot, moved);
            }
        }
        for (index, slot) in self.slots.iter_mut().enumerate() {
            if left == 0 {
                break;
            }
            if slot.is_none() {
                let moved = left.min(limit);
                *slot = Some(ItemStack {
                    item: item.to_owned(),
                    count: moved,
                });
                left -= moved;
                placed(index, moved);
            }
        }
        left
    }

    /// Whether all of `amounts` fit together.
    pub fn fits(&self, amounts: &[ItemAmount], limits: &impl StackLimits) -> bool {
        let mut trial = self.clone();
        amounts
            .iter()
            .all(|each| trial.add(&each.item, each.amount, limits) == 0)
    }

    /// Takes `amount` units of `item`, from the last slots first. Takes none and returns `false` if there are fewer.
    pub fn take(&mut self, item: &str, amount: u32) -> bool {
        if self.count(item) < amount {
            return false;
        }
        let mut left = amount;
        for slot in self.slots.iter_mut().rev() {
            if left == 0 {
                break;
            }
            if let Some(stack) = slot
                && stack.item == item
            {
                let moved = left.min(stack.count);
                stack.count -= moved;
                left -= moved;
                if stack.count == 0 {
                    *slot = None;
                }
            }
        }
        true
    }

    /// Whether there is enough for all of `cost` together.
    pub fn covers(&self, cost: &[ItemAmount]) -> bool {
        self.clone().pay(cost)
    }

    /// Takes all of `cost`. Takes none and returns `false` if something is short.
    pub fn pay(&mut self, cost: &[ItemAmount]) -> bool {
        let mut left = self.clone();
        let is_paid = cost.iter().all(|each| left.take(&each.item, each.amount));
        if is_paid {
            *self = left;
        }
        is_paid
    }
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new(DEFAULT_SLOTS)
    }
}

#[cfg(test)]
#[path = "slots.test.rs"]
mod tests;
