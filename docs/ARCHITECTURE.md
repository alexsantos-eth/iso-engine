# Architecture

## Layers

```text
your game            rules, content, artwork, menus
  └─ iso-engine      Macroquad: game loop, renderer, input, audio
       └─ iso-engine-core   grid, terrain, shadows, water, order: plain data
```

Dependencies only point down. `iso-engine-core` cannot open a window, read a file or keep global state, which is why
its tests need neither a GPU nor a display, and why it gives the same answer in a browser and in a server.

Next to the crates, `tools/iso_assets` makes the files that a game loads: it renders models with Blender and packs atlases. It
is Python, runs on the machine of who makes the game and never ships with it. `crates/iso-engine-core/tests/asset_tools.rs`
checks that what it writes is what `assets` and `lighting` read.

## What belongs in the engine

A mechanism belongs here; its content belongs to the game. Baking a shadow is a mechanism, the angle of the sun at
dusk is content. Finding a path is a mechanism, where the rabbits go is content.

Before adding something, ask:

- Would another isometric game want it?
- Does it work without naming a biome, an item or a sprite?
- Does it do nothing until the game asks for it?
- Does it leave the style to the game? Tools render plain matte models, and how yours look is a `Finish` of your own.

Four yeses, and it goes in.

Names follow the same rule. A material is called `Cover` here and grass in a game, and a lamp is not a campfire.
`.github/scripts/check-game-names.py` fails when the sources of the crates name a plant, an animal, an item or anything
else a game would bring. Tests, guides and examples are small games, so they can. If a word it rejects really is part of a
mechanism, take it out of the list in the same pull request and say why.

## Principles

- **Deterministic.** Anything that feeds the simulation is a pure function of its inputs and gives the same bits
  everywhere. That is what `det_math` is for. World generation never depends on the order chunks are visited in.
- **Configurable.** Every tuning value is a default, never a hidden constant. See [Configuration](CONFIGURATION.md).
- **One projection.** All screen positions come from `projection`, and all draw order from `scene_order`.
- **Work in slices.** Long jobs, such as baking shadows, are cut in steps that fit in a frame. The caller keeps the
  time budget.
- **No unsafe code.** `iso-engine-core` forbids it. `iso-engine` has one function, in `gpu`, because Macroquad has no safe
  way to make a texture of alpha alone, and what talks to the page in a browser, in `audio` and `device`.
- **Errors at the edges.** Configuration and files are checked when they come in; inside, the types make bad values
  impossible.

## Coordinates

| Space | Unit | Axes |
| --- | --- | --- |
| World | columns | `x` up and right, `y` up and left |
| Elevation | blocks | up; 0 is the shore |
| Screen | pixels | `x` right, `y` down |

A larger `x + y` is farther from the camera. Columns are centred on their coordinate: column 3 spans 2.5 to 3.5.

## A module

```text
crates/iso-engine-core/src/water/
  mod.md               the guide: what it is for, an example, its configuration
  mod.rs               declares and re-exports, nothing else
  shore.rs             one responsibility
  shore.test.rs        its tests
```

`mod.md` is part of the API reference, and its example runs as a test.
