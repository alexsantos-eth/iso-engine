# Building

Things the player puts in the world: what can be built, what it costs, whether there is room and how it goes up with the
player standing right there. What a thing is, what it costs and what it looks like belong to your game.

## Something in hand

While the player chooses where, a `Placing` goes with them: what they build is under their feet. When they say yes, they
are walked off it, and then it goes up. `plan` is a type of your own.

```rust
use iso_engine_core::building::{Placing, PlacingConfig, PlacingPlayer, PlacingStep};
use iso_engine_core::grid::WorldCoord;
use iso_engine_core::projection::GridPoint;

let config = PlacingConfig::DEFAULT;
let has_room = |_: &&str, cell: WorldCoord| cell.x >= 0;
let mut at = GridPoint { x: 4.0, y: 2.0 };

// A hut of two by two cells, which nobody may stand on.
let mut hut = Placing::new(&config, "hut", ((2, 2), false), at, has_room);
assert!(hut.fits);

// The player says yes. All the cells around are on their level.
assert_eq!(hut.confirm(&config, at, |_| Some(0)), PlacingStep::Waits);

// Every frame, until they are out.
let built = loop {
    let player = PlacingPlayer { at, steers: false, holds: false };
    match hut.follow(&config, player, 16.0, has_room) {
        PlacingStep::Walks(way) => {
            at.x += way.x * 0.1;
            at.y += way.y * 0.1;
        }
        PlacingStep::Raises => break Some(hut.cell),
        PlacingStep::Waits => {}
        PlacingStep::Stuck => break None,
    }
};
assert_eq!(built, Some(hut.cell));
hut.raised(false); // and the next hut is in hand
```

- Give the `way` to your walker as if the player had pushed the stick. If they walk on their own (`steers`), they are left
  to it.
- The way out is near, without a climb if it can be, and towards the viewer, so that what goes up does not hide the player.
- `raised(true)` goes on in a line: while the button is held, one more goes up behind the player as they walk. It is good
  for fences.
- With `is_flat`, the player may stay on it. Use it for the ground of a road.
- To change what is in hand, or to turn it, make a new `Placing`.

`level_ground` says whether cells are dry and on one level, and `is_near` whether something is close by.
In the loop of the engine, `Land::room_for` also looks at what already stands there, and a `Ghost` shows what is in hand.

## What can be built

`BuildCatalog` is the list, by shelves. A shelf may need something near, such as a forge for what is made of iron.
Read it from the files of your game, or write it in code:

```rust
use iso_engine_core::building::{BuildCatalog, BuildGroup, share_of};
use iso_engine_core::inventory::Inventory;

let shelves: Vec<BuildGroup<String>> = serde_json::from_str(r#"[
    { "id": "fences", "entries": [
        { "id": "gate", "raises": "oak_gate", "cost": [{ "item": "wood", "amount": 8 }] }
    ] }
]"#)?;
let list = BuildCatalog::new(shelves)?;

let (_, gate) = list.entry("gate").unwrap();
let mut bag = Inventory::new(4);
bag.add("wood", 10, &|_: &str| Some(50));
assert!(bag.pay(&gate.cost));

// Taking it down gives three quarters back.
assert_eq!(share_of(&gate.cost, (3, 4))[0].amount, 6);
# Ok::<(), Box<dyn std::error::Error>>(())
```

`raises` is a type of your game too. Here it is the name of an entity, and it may be an enum that also has roads.

## Configuration

`PlacingConfig` has how wide the player is, how soon what is in hand moves to the next cell, how the way out is chosen and
how long the player has to take it.
