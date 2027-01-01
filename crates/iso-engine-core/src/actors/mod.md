# Actors

Characters that walk, run, jump, take stairs, climb ledges and bump into things, in fixed steps.

```rust
use iso_engine_core::actors::{
    Ground, NoMoves, Obstacle, ScreenDirections, WalkerConfig,
};
use iso_engine_core::grid::WorldCoord;
use iso_engine_core::projection::GridPoint;
use iso_engine_core::terrain::{TerrainColumn, TerrainMaterial};

// A meadow with a rock on column (4, 0).
struct Meadow;

impl Ground for Meadow {
    fn column_at(&self, x: i32, y: i32) -> Option<TerrainColumn> {
        Some(TerrainColumn::new(WorldCoord { x, y }, 0, TerrainMaterial::Grass))
    }

    fn obstacles_at(&self, x: i32, y: i32) -> Vec<Obstacle> {
        let rock = Obstacle { side: Some(0.6), height: Some(0.5), ..Obstacle::WALL };
        if (x, y) == (4, 0) { vec![rock] } else { Vec::new() }
    }
}

const HERO: WalkerConfig = WalkerConfig {
    run_speed: 6.0,
    ..WalkerConfig::DEFAULT
};

let mut hero = HERO.spawn(&Meadow, GridPoint { x: 0.0, y: 0.0 });
hero.walk = ScreenDirections { up: true, right: true, ..Default::default() }.on_ground();
hero.running = true;
HERO.step(&mut hero, &Meadow, &mut NoMoves, 60);

assert!(hero.x < 4.0, "the rock is in the way");
assert_eq!(hero.feedback.bumps, 1, "and it ran into it");
```

## Parts

- `Ground` is the world under its feet: the columns and the `Obstacle`s on each one. An obstacle blocks a square, which
  can be smaller than its column and anywhere on it, and has a base and a height: what is low is jumped over and what is
  high is walked under. The animals of [`creatures`](crate::creatures) live on the same `Ground`.
- `Walker` is the state of one actor. Whoever drives it, a player or a rule, sets `walk`, `running` and `jump_held`, and
  calls `WalkerConfig::jump`. `WalkerConfig::step` does the rest.
- `Walker::render_position` is where to draw it between two ticks. `jump_phase`, `ledge_progress` and
  `WalkerConfig::pace` choose its pose, and `facing_of` the drawing that fits the way it goes.
- `Feedback` counts jumps, landings and bumps, with their strength and place, for sounds and dust.
- `BodyConfig` answers questions about the ground without moving anyone: `can_stand_on`, `support_at`, `block_reason`
  and `find_spawn`, which returns the nearest column of any kind if it can stand on none, and the point itself on an
  empty map.

## What it does

- It slides along walls and steps aside for small corners. What it hits hard throws it back, and what moves onto it
  pushes it out.
- A press just before landing or just after leaving an edge still jumps. Releasing the key early makes the jump shorter.
- Stairs are entered by their ends and walked up and down tread by tread. Higher blocks need `body.climbs_ledges`, or a
  jump.
- It never gets lost: a fall out of the world ends on the last ground it stood on, and if it is trapped it returns to
  where it jumped from.

## Your own moves

`Moves` adds what only your game has. Each method has a default that does nothing. With `floats` and `float` an actor
swims, with `lift` it flies, and `gait` changes its pace. Set `body.wades` too, so that it walks into the water:

```rust
use iso_engine_core::actors::{Gait, Moves, Walker};

#[derive(Default)]
struct Swimmer {
    swimming: bool,
}

impl Moves for Swimmer {
    fn carries(&self) -> bool {
        self.swimming
    }

    fn gait(&self, _: &Walker) -> Option<Gait> {
        self.swimming.then_some(Gait { step: 0.1, accel: 0.02, brake: 0.01 })
    }

    fn floats(&self) -> bool {
        true
    }

    fn float(&mut self, walker: &mut Walker, level: f64) {
        self.swimming = true;
        walker.elevation = level;
        walker.height = -0.3;
        walker.vertical_speed = None;
    }

    fn let_go(&mut self) {
        self.swimming = false;
    }
}
```

## Configuration

`WalkerConfig` has the speeds and one part for each thing: `BodyConfig`, `JumpConfig`, `StairsConfig`, `LedgeConfig`,
`BumpConfig` and `RescueConfig`. Speeds are columns per second. Accelerations and pushes are columns per tick.

How slippery a material is belongs to the material: see `Material::grip`. `Ground::grip_on` can answer for each column.
