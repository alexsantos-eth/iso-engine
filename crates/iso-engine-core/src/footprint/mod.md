# Footprint

The cells something stands on, how much of them it blocks, and how its drawing is cut so that characters can walk
behind it.

```rust
use iso_engine_core::footprint::{Collision, Footprint, FootprintAxis};
use iso_engine_core::grid::WorldCoord;

// A house three cells long and two deep, with a doorway in the middle of its front row.
let house = Footprint::new(3, 2, FootprintAxis::X);
let walls = Collision::PerCell(vec![1.0, 0.0, 1.0, 1.0, 1.0, 1.0]);

let anchor = WorldCoord { x: 4, y: 7 };
assert_eq!(house.cells(anchor).len(), 6);
assert_eq!(walls.side_at(house, (1, 0)), 0.0);
assert_eq!(walls.side_at(house, (1, 1)), 1.0);
```

- `Footprint` runs from its anchor, the cell nearest to the camera, along `x` or `y`. Pass its `cells` to a
  `grid::SpatialIndex` to keep others off them.
- `Collision` is a square for each cell, a list of them, or a single one over the middle. `squares_at` gives what to
  test a character against; its `CollisionArm`s stretch a post into a fence.
- `strip_count`, `strip_cell`, `strip_cells` and `strip_origin` cut a wide sprite in one strip for each screen column
  it covers. Give each strip the draw key of its own cell, and a character passes behind one end and in front of the
  other.
