# Minimap

The world around the player as a small round picture, and the way to what is far. This module makes the picture and knows
where things go on it. `iso_engine::minimap` puts it on the screen.

```rust
use iso_engine_core::grid::WorldCoord;
use iso_engine_core::minimap::{MapGrid, MinimapConfig, marks_around};

let here = WorldCoord { x: 10, y: 4 };
let map = MinimapConfig::DEFAULT;

// What is in each column. Here there is a sea to the west, and the far east was never discovered.
let grid = MapGrid::sample(here, map.radius, |cell| match cell.x {
    ..0 => Some(("water", -1)),
    0..25 => Some(("grass", cell.y / 8)),
    _ => None,
});
let picture = map.paint(&grid, |(material, elevation)| {
    let colour = if *material == "water" { [60, 120, 200] } else { [110, 160, 70] };
    (colour, *elevation)
});
assert_eq!(picture.len(), grid.side() * grid.side() * 4);

let signs = marks_around(here, map.radius, [(WorldCoord { x: 12, y: 4 }, "inn")]);
assert_eq!((signs[0].dx, signs[0].kind), (2, "inn"));
```

The picture has `+x` to the right and `+y` up. Draw it turned an eighth of a turn to the left, and it looks the way the
world does on the screen. `MapMark::offset` and `map_offset` already count with that turn.

`MapRefresh` says when to make it again: when the player changes column, and now and then, because new chunks may have
arrived.

## Compass

A `Bearing` is the way to somewhere, near or far, with the same turn as the map:

```rust
use iso_engine_core::minimap::Bearing;
use iso_engine_core::projection::GridPoint;

let home = GridPoint { x: 0.0, y: 0.0 };
let way = Bearing::between(GridPoint { x: -30.0, y: -40.0 }, home).unwrap();
assert_eq!(way.distance, 50.0);
assert!(way.angle.abs() < 0.2, "home is almost straight up");
```

## Configuration

`MinimapConfig` has how far the map shows, how often it is made again, how much height changes a colour and the colour of
what was not discovered. The colours of the ground belong to your game.
