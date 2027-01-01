# Debris

Things that come apart into the pieces they were made of, and go together again from them.

```rust
use iso_engine_core::debris::{DebrisConfig, EntityParts, Floor, Part, blast};

let part = |piece: &str, height: f64| Part {
    piece: piece.to_owned(),
    at: [0.0, 0.0, height],
    sprite: format!("pieces/{piece}"),
    shift: [0.0, 0.0],
    collect: false,
};
let tree = EntityParts {
    tiles: [1, 1, 2],
    parts: vec![part("trunk", 0.0), part("crown", 85.0)],
};

// The tree stood on column (4, 7), two blocks up. Each piece falls over the terrain around it.
let ground = |_, _| Some(Floor { top: 2.0, water: false });
for fragment in blast(&tree, 1) {
    let body = DebrisConfig::DEFAULT.settle(&fragment, [4.5, 7.5], 2.0, &ground);
    assert!(body.resting);
    assert!((body.at[2] - 2.0).abs() < 1e-9);
}
```

## Parts

- `EntityParts` lists the pieces of a model. `PartsCatalog::parse` reads those of a whole game from JSON.
- `blast` throws them out from the middle. The same seed always breaks a model the same way.
- `DebrisConfig::pose_at` says where a piece is at any moment on flat ground, without keeping any state.
- `Body` falls over real terrain in fixed steps: it drops to lower columns, turns back from taller ones and floats on
  water. `DebrisConfig::settle` runs it to the end, to know where a piece will lie.
- `DebrisConfig::build_pose_at` is the blast run backwards, from the ground up, and `build_ms` is how long it takes.

## Model units

Pieces are measured in the units of the modelling tool. `ModelUnits` says how many make a tile and a block. The axes of
a model run the other way to the grid's, and `ModelUnits::to_grid` turns them.

## Configuration

`DebrisConfig` holds the gravity, the strength of the blast, the bounces, and how pieces fade and arrive. Its methods
are the functions of this module.
