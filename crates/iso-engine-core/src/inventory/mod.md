# Inventory

What a player carries: a row of slots, each with a stack of one item, and a belt for what takes no slot, such as tools.
Items are ids of your game. The engine only asks how many of each share a slot.

```rust
use iso_engine_core::inventory::{Inventory, ItemAmount};

let stacks = |item: &str| match item {
    "wood" | "stone" => Some(50),
    "crown" => Some(1),
    _ => None, // not an item of this game
};

let mut bag = Inventory::new(3);
assert_eq!(bag.add("wood", 60, &stacks), 0, "nothing was left over");
assert_eq!(bag.slots()[0].as_ref().unwrap().count, 50);
assert_eq!(bag.slots()[1].as_ref().unwrap().count, 10);

let door = [ItemAmount::new("wood", 20), ItemAmount::new("stone", 1)];
assert!(!bag.pay(&door), "there is no stone, so the wood stays too");
bag.add("stone", 1, &stacks);
assert!(bag.pay(&door));
assert_eq!(bag.count("wood"), 40);
```

Instead of a closure, your catalogue of items can implement `StackLimits`.

- `add` fills the stacks there are before it opens a slot, and returns what did not fit. `add_with_slots` also tells
  where each unit went, to make those slots jump on the screen.
- `fits` says whether several things fit together, before you pick them up.
- `take` and `pay` empty the last slots first. They take everything or nothing. `covers` only asks.

`ItemAmount` can be read from the files of your game, for its prices and rewards.

## The belt

A `Belt` holds one id per unit, in the order they were gained. `best` picks the one to use. What makes one better is a
rule of your game:

```rust
use iso_engine_core::inventory::Belt;

let mut belt: Belt = ["stone_axe", "lantern"].into_iter().collect();
belt.give("iron_axe");

let chops = |id: &str| match id {
    "stone_axe" => Some(1),
    "iron_axe" => Some(3),
    _ => None,
};
assert_eq!(belt.best(chops), Some("iron_axe"));
```

## Saving it

`CarriedFormat` writes both in the `systems` of a [save](crate::world), beside its other parts, and reads them again. If
your game no longer has an item, it is left out and told in `dropped`. A stack over its limit is trimmed, and slots
over the capacity are lost.

```rust
use iso_engine_core::inventory::{Carried, CarriedFormat};
use serde_json::json;

let stacks = |_: &str| Some(99);
let mut carried = Carried::default();
carried.inventory.add("wood", 5, &stacks);

let systems = CarriedFormat::DEFAULT.write(json!({}), &carried);
let back = CarriedFormat::DEFAULT.read(&systems, 12, &stacks, |_| true).unwrap();
assert_eq!(back.carried, carried);
```

## Configuration

| Value | Sets |
| --- | --- |
| `Inventory::new` | How many slots. `Inventory::default()` has `DEFAULT_SLOTS` |
| `StackLimits` | Units of each item in a slot |
| `CarriedFormat` | Name and version of its part of the save |
