# iso-engine

An isometric game engine for Rust, built on [Macroquad](https://macroquad.rs). It runs natively and on the web, and
gives you what an isometric world needs before the first rule of your game is written: a grid, terrain, draw order,
shadows, water and a camera that agree with each other.

![Hills, sand and water drawn by the terrain example](docs/images/terrain-example.png)

```sh
cargo run --example terrain
```

Move with WASD or the arrow keys, zoom with the wheel, press space for another world and hold T to make time fly.

`cargo run --example walk` puts a character on it, who runs, jumps, climbs and scares the hens.

![The same hills at night, with campfires](docs/images/night-example.png)

`cargo run --example night` lights campfires and blurs what is far. Press space for the next phase of the day.

![A forest where a tree turns see-through to show who is behind it](docs/images/forest-example.png)

`cargo run --example forest` draws sprites from an atlas, with shadows and smoke. Trees sway, and let you see who is
behind them.

![A toy boat on a lake with foam on its shores](docs/images/lake-example.png)

`cargo run --example lake` paints water with a shader. Steer the boat to leave a wake and see its
reflection.

![Trees in the hills throwing long shadows on the ground and on each other](docs/images/shadows-example.png)

`cargo run --example shadows` bakes the shadows of a forest. Press space to move the sun and F to fell a tree.

![An island of blocks with a road, sand and waves on its shores](docs/images/blocks-example.png)

`cargo run --example blocks` draws the ground with artwork from an atlas. Lay roads with the mouse and see them join.

![A campfire with sparks and smoke on a snowy night](docs/images/sparks-example.png)

`cargo run --example sparks` lights a fire under the snow. Press anywhere to throw sparks.

![A shore seen from above, a list of actions with their keys and a stick for the thumb](docs/images/controls-example.png)

`cargo run --example controls` lets you change its keys, walk with a stick and look around with the mouse.

![A shore with rings where two bells rang and a wide ring around the listener](docs/images/sounds-example.png)

`cargo run --example sounds` lets you hear the water as you come close and ring bells on the hills with the mouse.

![A dark shore behind a loading bar and a line of text](docs/images/start-example.png)

`cargo run --example start` loads behind a bar, speaks your language and opens where you left it.

![A forest by the sea in the evening, lit by lamps, with a see-through one about to be built and a round map in a corner](docs/images/game-example.png)

`cargo run --example game` is a small game from beginning to end: find ten mushrooms before the night comes. Lamps light the
evening, the trees sway and you hear the sea as you come close. A map, a compass and a bag go with you.
Fell trees with E and build lamps with B: the keys are taught as you go.

![The same shore twice: in the evening with a lamp just built, and at noon](docs/images/testbed-example.png)

`cargo run --example game -- --scene crates/iso-engine/examples/game/scenes/evening.json` plays what a file says and keeps
pictures of it. They come out the same each time.

![An island with two terraces, houses, lamps and a pond, and a panel with the tools of an editor](docs/images/maker-example.png)

`cargo run --example maker` is an editor: raise an island, paint it and build on it with the mouse. It is saved.

![A cursor that pushes a stick to its rim, and the same lesson with the keys of a keyboard](docs/images/guide-example.png)

`cargo run --example guide` plays the gestures that teach a player what to touch or which keys to press.

![Two villages of small houses joined by roads, by the sea](docs/images/villages-example.png)

`cargo run --example villages` lays villages on the hills with the roads between them. Press space for another country.

![A village of small houses at dusk, with the lamps lit](docs/images/kit-example.png)

`cargo run --example kit` is a village whose artwork comes from a hundred lines of Python, through Blender.
[Making artwork](docs/ASSETS.md) tells how.

## Status

Early. The engine is being taken out of a finished game, part by part. The logic (`iso-engine-core`) and the renderer
(sprites, the ground, the scene shader, shadows, particles and the last pass over the picture) have landed, and so have the
input, the sound, the saves and the languages. So is the game loop. The [roadmap](docs/ROADMAP.md) lists what is in and what is not.

## Crates

| Crate | What it is |
| --- | --- |
| [`iso-engine`](crates/iso-engine) | What a game depends on: everything below, plus Macroquad |
| [`iso-engine-core`](crates/iso-engine-core) | The logic, with no window, GPU or files; use it alone in servers and tools |

[`tools`](tools) are not crates but commands, in Python: `iso_assets` makes the artwork, `iso_web` the site of a game, and `iso_ci` the
pictures and previews of its pull requests, through the [`actions`](actions) for GitHub.

## Documentation

- [Getting started](docs/GETTING_STARTED.md): from an empty project to a world on screen.
- [Making artwork](docs/ASSETS.md): from models written in code to an atlas with normal maps.
- [Publishing a game](docs/DEPLOYMENT.md): a site that phones can install, and pictures of each pull request.
- [Configuration](docs/CONFIGURATION.md): every default and how to change it.
- [Architecture](docs/ARCHITECTURE.md): how the parts fit and what belongs in the engine.
- [Contributing](CONTRIBUTING.md): rules and checks.
- [Roadmap](docs/ROADMAP.md): the migration, one pull request at a time.

The API reference is built with `cargo doc --open`. Each module opens with a guide and an example that is run as a
test, so the examples cannot go stale.
