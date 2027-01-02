# iso-engine-core

The graphics-free half of [iso-engine](https://github.com/alexsantos-eth/iso-engine): grid, projection, terrain,
pathfinding, shadows, water, wind, draw order and fixed-step simulation. It has no window, no GPU, no files and no global
state, so every rule can be tested on its own and gives the same result on every platform.

Most games depend on `iso-engine`, which re-exports all of this. Use this crate directly for servers, tools and tests.

| Module | What it gives you |
| --- | --- |
| `grid` | Typed coordinates, chunks and spatial containers |
| `projection` | Ground to screen and back |
| `camera` | Following, zooming, looking around and culling |
| `touch` | A stick under the thumb, taps and gestures of two fingers |
| `sound` | How loud things are from where you are, calls now and then, higher notes |
| `i18n` | Texts in several languages, and a check that none is missing |
| `terrain` | Seeded landscapes of your own materials, tile masks and surface variation |
| `paths` | A\* and roads |
| `settlements` | Villages with streets and lots, and the roads between them |
| `biomes` | Regions with a nature of their own |
| `wfc` | Chunks filled by rules, with wave function collapse |
| `world` | Chunks made, filled, shown and forgotten as the player moves, and their saves |
| `actors` | Characters that walk, run, jump, climb and bump into things |
| `creatures` | Animals that stroll near their home, hop, flee and make way |
| `footprint` | Things of several cells, what they block and how they are drawn |
| `debris` | Models that come apart into pieces and go together again |
| `lighting` | Baked, received, round, silhouette and fire shadows |
| `water` | Reflections, shore distance and wakes |
| `particles` | Small things that are thrown, fly for a while and go |
| `wind` | What sways and what floats, moved by the same gusts |
| `scene_order` | Draw order and fading of what hides the character |
| `assets` | Atlas manifest, sprite placement and slicing |
| `simulation` | Fixed steps from variable frames |
| `time` | The age of the world and a day with the phases you want |
| `inventory` | Slots, a belt for tools, prices paid whole, and their saves |
| `guide` | What the player has learnt, what to teach next and the steps of a goal |
| `building` | What can be built, what it costs and how it goes up with the player standing there |
| `maker` | The rules of a map editor: strokes, what can be taken back, colours chosen by hand |
| `minimap` | The world around the player as a small picture, and the way to what is far |
| `testbed` | Scenes written in a file that a game plays on its own, and what they came to |
| `perf` | Where the time of each frame goes |
| `random` | Chance that repeats with its seed |
| `det_math` | Trigonometry with the same bits everywhere |

## Defaults you can change

Every tuning value has a default that works out of the box and a configuration type to change it. Set the fields you
care about and take the rest from `DEFAULT`:

```rust
use iso_engine_core::lighting::FireShadowConfig;

let bonfire = FireShadowConfig {
    reach: 8.0,
    ..FireShadowConfig::DEFAULT
};
assert!(bonfire.strength(5.0) > 0.0);
```
