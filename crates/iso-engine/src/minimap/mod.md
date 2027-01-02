# Minimap

The world around the player on a small round map, and a compass for what is farther. What they
[are made of](iso_engine_core::minimap), `MinimapConfig`, `MapMark` and `Bearing`, is here too.

```rust,no_run
use iso_engine::macroquad::prelude::*;
use iso_engine::minimap::{Bearing, CompassStyle, Minimap, MinimapStyle};
use iso_engine::prelude::*;

/// Draws the map in a corner, with the way home under it. Call it from `Game::interface`.
fn draw_map(engine: &Engine<TerrainGenerator>, map: &mut Minimap, hero: GridPoint, home: GridPoint) {
    let here = iso_engine::actors::column_of(hero);
    let elapsed_ms = f64::from(get_frame_time()) * 1000.0;
    let made = map.update(here, elapsed_ms, |cell| engine.land.column_at(cell), |column| {
        match column.surface {
            BasicMaterial::Water => [70, 130, 200],
            BasicMaterial::Shore => [220, 200, 140],
            _ => [110, 160, 70],
        }
    });
    if made {
        map.set_marks([(iso_engine::actors::column_of(home), ())]);
    }
    let middle = (screen_width() - 90.0, 90.0);
    MinimapStyle::DEFAULT.draw(map, middle, 150.0, |()| ORANGE);
    CompassStyle::DEFAULT.draw((middle.0, 200.0), 48.0, Bearing::between(hero, home));
}
```

The map costs little: it is a texture of one pixel per column that is made again only when the player changes column, and
now and then. Columns that are not in memory have the colour of the undiscovered, so keep `radius` within the
chunks that are kept.

The kind of a sign is a type of your game: an enum with what can be on the map, for example. In the loop,
`Land::entities_around` gives the entities that may need one.

## Your own look

`MinimapStyle` and `CompassStyle` are plain, for a game that has no art for them. With art of your own, draw in this order:

1. `Minimap::draw_land`, a little wider than the hole of your frame.
2. Your frame.
3. Your sign for each of `Minimap::placed_marks`, and the player in the middle.

## Configuration

| Type | Sets |
| --- | --- |
| `MinimapConfig` | How far it shows, how often it is made, how height shades it and the undiscovered |
| `MinimapStyle` | Ring, signs and player of the plain map |
| `CompassStyle` | Face and needle of the plain compass |
