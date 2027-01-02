# Creatures

Animals and other characters that live their own life: they are born at home, rest, stroll nearby and flee. They go from
cell to cell in fixed steps, and the same seed always gives the same ones doing the same things.

```rust
use iso_engine_core::actors::{Ground, Obstacle};
use iso_engine_core::creatures::{BirthRule, Crowd, FleeConfig, Species, WanderConfig};
use iso_engine_core::grid::{ChunkCoord, WorldCoord};
use iso_engine_core::terrain::{TerrainColumn, BasicMaterial};

struct Meadow;

impl Ground for Meadow {
    fn column_at(&self, x: i32, y: i32) -> Option<TerrainColumn> {
        Some(TerrainColumn::new(WorldCoord { x, y }, 0, BasicMaterial::Cover))
    }

    fn obstacles_at(&self, _: i32, _: i32) -> Vec<Obstacle> {
        Vec::new()
    }
}

// The species of your game.
#[derive(Clone, Copy)]
enum Animal {
    Sheep,
    Hen,
}

impl Species for Animal {
    fn wander(&self) -> WanderConfig {
        match self {
            Self::Sheep => WanderConfig::DEFAULT,
            Self::Hen => WanderConfig {
                speed: 0.9,
                flee: Some(FleeConfig::DEFAULT),
                ..WanderConfig::DEFAULT
            },
        }
    }
}

const SHEEP: BirthRule = BirthRule { label: "sheep", id_bits: 1 << 42, ..BirthRule::DEFAULT };
const HENS: BirthRule = BirthRule { label: "hens", id_bits: 1 << 43, ..BirthRule::DEFAULT };

let seed = 7;
let live = [ChunkCoord { cx: 0, cy: 0 }, ChunkCoord { cx: 1, cy: 0 }];
let player = WorldCoord { x: 3, y: 3 };
let on_cover = |_, column: &TerrainColumn| column.surface == BasicMaterial::Cover;

let mut crowd = Crowd::default();
crowd.sync(&live, |chunk| {
    let mut born = SHEEP.births(seed, chunk, &Meadow, Animal::Sheep, on_cover);
    born.extend(HENS.births(seed, chunk, &Meadow, Animal::Hen, on_cover));
    born
});
crowd.set_threat(Some(player));
crowd.step(&Meadow, |cell| cell == player, 200);

assert!(crowd.iter().any(|creature| creature.cell != creature.home), "they stroll");
```

## Parts

- `Species` is what your game implements: how it wanders, the size of its body and its looks. Each method has a default.
- `BirthRule` gives the creatures of a chunk. Your closure says which columns suit them, and `Cover` asks for tall things
  around, such as trees.
- `Crowd` keeps the creatures of the live chunks. Call `sync` with those chunks and `step` with the ticks that went by.
  They are not saved: when a chunk comes back they are born again at home.
- `Creature` is one of them. `render_pose` is where to draw it between two ticks; `motion`, `climbing` and `hopping`
  choose its pose, `direction` the way it faces and `look` its tint and size. Each new `footfalls` is a step to be heard.

## What it does

- It rests, picks an open neighbour at random, strolls a few cells that way and rests again, always within its leash.
- It walks in eight directions without cutting corners. Water, solid things and steps of two blocks close its way.
- With `climbs` it takes stairs and blocks one higher. With `drops` it walks off a block onto ground one lower.
- No two of them claim the same cell, and none enters a cell you say is taken.
- With `flee` it bolts from the `Crowd::set_threat` cell when it is near.
- Whoever `Crowd::set_presser` puts against its body throws it out, as a body is thrown out of a wall: away from the
  presser and the harder the deeper it is in, then it slides on, up to `drift` columns from its cell, and settles back onto it (`offset`, `knock`) once the presser is no longer beside it: it never settles back into a body, so it does not shake. It
  stops at water, walls and other levels, and does not give way by stepping.

To move one without a crowd, use `step_creature`, or `plan_step` to ask where it could go.

## Configuration

`WanderConfig` is the character of a species, with `HopConfig` and `FleeConfig` for what only some do. `StepConfig` is
how stairs, climbs and falls go. Speeds are columns per second.
