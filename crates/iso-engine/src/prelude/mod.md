# Prelude

The types nearly every game touches, in one import:

```rust
use iso_engine::prelude::*;

let generator = TerrainGenerator::new(TerrainConfig::default()).expect("the defaults are valid");
let column = generator.column_at(WorldCoord { x: 0, y: 0 });
assert_eq!(column.coord, WorldCoord { x: 0, y: 0 });
```

`Game`, `Engine`, `Ghost` and what they ask for are here too; the [`game`](crate::game) module explains them.

Everything else stays in its module, such as `iso_engine::lighting` or `iso_engine::water`. Macroquad is re-exported as
`iso_engine::macroquad`, so a game always uses the version the engine was built with.
