# Roadmap

The engine comes out of [Armada](https://github.com/alexsantos-eth/armada-engine), a finished game, in small steps.
At each step the game must look and play exactly as before: it links the engine as a git submodule and moves to
the new version in its own pull request.

A step is done when the code, its tests, its guide and its configuration are here, and the game no longer has a copy.

| # | Step | Brings | Status |
| ---: | --- | --- | --- |
| 1 | Core | Grid, projection, terrain, paths, shadows, water, draw order, atlas data, camera, fixed step | Done |
| 2 | Day and materials as data | A day cycle with any number of phases; terrain materials declared by the game | Done |
| 3 | World | Entities of several cells, pieces and debris; biomes and wave function collapse; chunk manager with a configurable budget and chunk size; saves of the world | Done |
| 4 | Actors | Walking, jumping and collisions; camera focus; animal behaviour as a mechanism | Done |
| 5 | Renderer | Tiles of each material, scene shader with normal maps, atlas and sprites, shadows, point lights, bloom, depth of field, x-ray, water, particles, performance tools | Done |
| 6 | Devices | Keyboard with rebinding, touch stick, sound, files for the saves, loading, languages | Done |
| 7 | Game | A `Game` trait and one `EngineConfig` with every default; a complete small game as example | Done |
| 8 | Ready-made systems | Inventory, building, minimap and compass, on-screen guide, villages and roads (off until asked for) | Done |
| 9 | Tools | Blender to atlas pipeline, scene testbed with screenshots, map maker, web deployment | Done |

Step 5 lands in parts: the last pass over the picture, lamps and the performance log came in 0.8; the atlas, its
sprites and the drawing queue in 0.9; the scene shader, which also paints the water, in 0.10;
the shadows of the world in 0.12 and the blocks of the ground in 0.13. Reflections and
the wind came in 0.14, and particles, the last part, in 0.15.

Step 6 lands in parts too: the keyboard, the fingers and looking around came in 0.16, sound in 0.17, and saves, loading
and languages, the last part, in 0.18.

Step 7 landed in parts: the loop, the trait, the configuration and the first small game came in 0.19; lamps, reflections,
wind and sound inside that loop, in 0.20.

Step 8 landed in parts: inventory, minimap and compass came in 0.21, building in 0.22, the on-screen guide in 0.23 and
villages and roads, the last part, in 0.24.

Step 9 landed in parts: models to atlas came in 0.25, the testbed in 0.26, the map maker in 0.27, and the
site of a game with the pictures of its pull requests, the last part, in 0.29.

Step 3 comes before the renderer, which needs entities to be data.

## What stays in the game

The style of the artwork, the look of each biome, plant and animal, the phases of its day, special moves, its interface and menus, items,
economy, combat, story and online accounts.
